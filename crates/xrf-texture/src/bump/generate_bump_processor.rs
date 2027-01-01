use std::path::{Path, PathBuf};

use xrf_dds::{DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_image::RgbaImage;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobOutcome, JobScope};
use xrf_math::EPS_S;

use crate::bump::bump_normal_map::BumpNormalMap;
use crate::bump::generate_bump_gloss::GenerateBumpGloss;
use crate::bump::generate_bump_options::GenerateBumpOptions;
use crate::bump::generate_bump_result::GenerateBumpResult;
use crate::bump::grey_plane::GreyPlane;
use crate::job_phases::TEXTURE_PHASE_GENERATE_BUMP;
use crate::output::{TextureDiskWriter, TextureFileWriter};

/// Suffix of a texture's own bump, as the shipped ones are named.
const BUMP_SUFFIX: &str = "_bump";

/// Suffix of the half with the compression error and the height, `#.dds` in `DXTCompressBump`.
const COMPANION_SUFFIX: &str = "#";

/// Encoded value of a zero difference, the middle of the byte range.
const ERROR_BIAS: i32 = 128;

/// Middle the height plane is shifted onto, one below the midpoint the SDK uses everywhere else.
const HEIGHT_CENTER: i32 = 127;

/// Levels a byte holds.
const LEVELS: usize = 256;

/// Steps the generation reports, always the same as in `DXTCompressBump`.
const GENERATE_STEPS: u64 = 7;

/// Generator of the two textures the renderer binds for a bumped surface, a port of `DXTCompressBump`
/// (`xray/trunk/xrDXT/NormalMapGen.cpp`).
///
/// The second half stores the normals that the first half's compression lost, so the first is encoded and decoded
/// before the second is made. The SDK always encodes DXT5; [`GenerateBumpOptions::format`] picks the encoder here, and
/// the error plane follows it.
pub struct GenerateBumpProcessor {}

impl GenerateBumpProcessor {
  /// Generates the pair and puts both halves beside each other, neither before both are written, so that one that
  /// cannot be written leaves the old pair.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::generate_into`], or an IO error when a half cannot be put in place.
  pub fn generate(options: &GenerateBumpOptions) -> XrfResult<GenerateBumpResult> {
    let mut writer: TextureDiskWriter = TextureDiskWriter::default();
    let result: GenerateBumpResult = Self::generate_into(options, &mut writer)?;

    writer.publish()?;

    Ok(result)
  }

  /// Generates the pair and passes both halves to `writer`, bump first; a cancelled run passes neither.
  ///
  /// [`GenerateBumpResult::is_gloss_too_dark`] reports a gloss that is too dark.
  ///
  /// # Errors
  ///
  /// Returns an error when the height is empty, a normal map or gloss mask differs in size, encoding fails, or `writer`
  /// refuses a half.
  pub fn generate_into(
    options: &GenerateBumpOptions,
    writer: &mut dyn TextureFileWriter,
  ) -> XrfResult<GenerateBumpResult> {
    if options.height.width() == 0 || options.height.height() == 0 {
      return Err(XrfError::invalid(format!(
        "A {} by {} height picture holds no texel to derive a bump from",
        options.height.width(),
        options.height.height()
      )));
    }

    let steps: JobScope = options.job.enter(TEXTURE_PHASE_GENERATE_BUMP, Some(GENERATE_STEPS));
    let [bump_path, companion_path]: [PathBuf; 2] = Self::pair_paths(&options.bump);

    let stopped = |gloss_power: f32| GenerateBumpResult {
      outcome: JobOutcome::Cancelled,
      bump: bump_path.clone(),
      companion: companion_path.clone(),
      mipmap_levels: 0,
      gloss_power,
    };

    options.job.set_detail(Some(String::from("Reading the height")));

    let height: GreyPlane = GreyPlane::from_rgb_average(&options.height);

    steps.advance();
    options.job.set_detail(Some(String::from("Deriving the normals")));

    let normals: RgbaImage = Self::resolve_normals(options, &height)?;

    // Each picture is freed once the next is made from it; a 4096 square one takes 67 MB.
    drop(height);
    steps.advance();
    options.job.set_detail(Some(String::from("Reading the gloss")));

    let gloss: GreyPlane = Self::resolve_gloss(options)?;
    let gloss_power: f32 = gloss.average();

    steps.advance();

    if options.job.is_cancelled() {
      return Ok(stopped(gloss_power));
    }

    options.job.set_detail(Some(String::from("Encoding the normals")));

    // The first half as the engine reads it: gloss in red, then the normal's three channels reversed.
    let bump: DdsMipChain = Self::build_chain(Self::pack_bump(normals, &gloss), options)?;

    drop(gloss);

    let encoded_bump: DdsFile = Self::encode(&bump, options)?;

    steps.advance();

    if options.job.is_cancelled() {
      return Ok(stopped(gloss_power));
    }

    options
      .job
      .set_detail(Some(String::from("Measuring what the encoder lost")));

    // The second half corrects the encoded file, so its pixels are decoded back from memory; a cancelled run must not
    // have written it to disk.
    let restored: RgbaImage = encoded_bump.decode_rgba(0)?;
    let bump: RgbaImage = bump
      .into_base()
      .ok_or_else(|| XrfError::invalid("Cannot measure a bump of no mip level"))?;
    let stored_levels: [u8; LEVELS] = Self::center_levels(&Self::count_levels(&options.height), options.virtual_height);
    let companion: RgbaImage = Self::pack_companion(&bump, restored, &options.height, &stored_levels);

    drop(bump);
    steps.advance();
    options.job.set_detail(Some(String::from("Encoding the height")));

    let encoded_companion: DdsFile = Self::encode(&Self::build_chain(companion, options)?, options)?;

    steps.advance();

    // The last check: past here both halves are written.
    if options.job.is_cancelled() {
      return Ok(stopped(gloss_power));
    }

    options.job.set_detail(Some(String::from("Writing the pair")));

    writer.write(&bump_path, &encoded_bump)?;
    writer.write(&companion_path, &encoded_companion)?;

    steps.advance();
    options.job.set_detail(None);

    Ok(GenerateBumpResult {
      outcome: JobOutcome::Completed,
      bump: bump_path,
      companion: companion_path,
      mipmap_levels: encoded_bump.metadata().mipmap_levels,
      gloss_power,
    })
  }

  /// Returns the external normal map when there is one, or the normals derived from the height.
  fn resolve_normals(options: &GenerateBumpOptions, height: &GreyPlane) -> XrfResult<RgbaImage> {
    let Some(normal_map) = &options.normal_map else {
      return Ok(BumpNormalMap::derive(height, options.virtual_height));
    };

    if normal_map.dimensions() != options.height.dimensions() {
      return Err(XrfError::invalid(format!(
        "External normal map is {}x{} and the height is {}x{}, which cannot be packed together",
        normal_map.width(),
        normal_map.height(),
        options.height.width(),
        options.height.height()
      )));
    }

    Ok(normal_map.clone())
  }

  /// Returns the gloss plane of a mask, a constant or the height's alpha.
  fn resolve_gloss(options: &GenerateBumpOptions) -> XrfResult<GreyPlane> {
    match &options.gloss {
      GenerateBumpGloss::Mask(mask) => {
        if mask.dimensions() != options.height.dimensions() {
          return Err(XrfError::invalid(format!(
            "Gloss mask is {}x{} and the height is {}x{}, which cannot be packed together",
            mask.width(),
            mask.height(),
            options.height.width(),
            options.height.height()
          )));
        }

        Ok(GreyPlane::from_rgb_average(mask))
      }
      GenerateBumpGloss::HeightAlpha => Ok(GreyPlane::from_channel(&options.height, 3)),
      GenerateBumpGloss::Constant(level) => Ok(GreyPlane::filled(
        options.height.width(),
        options.height.height(),
        Self::quantize_byte(*level * 255.0),
      )),
    }
  }

  /// Packs the first half: gloss in red, the normal reversed into the other three (`it_gloss_rev`).
  ///
  /// The shader reads `Nu.wzy` as the normal. The gloss is stored one above its value, as the SDK does without
  /// explanation.
  fn pack_bump(mut normals: RgbaImage, gloss: &GreyPlane) -> RgbaImage {
    let width: usize = normals.width() as usize;

    normals
      .par_chunks_mut(width * 4)
      .zip(gloss.get_bytes().par_chunks(width))
      .for_each(|(row, gloss)| {
        for (texel, level) in row.as_chunks_mut::<4>().0.iter_mut().zip(gloss) {
          let [x, y, z, _]: [u8; 4] = *texel;

          *texel = [level.saturating_add(1), z, y, x];
        }
      });

    normals
  }

  /// Packs the second half: the first half's loss and the height (`it_difference` then `it_height_rev`).
  ///
  /// The error is two thirds of the difference, biased onto the middle of the byte range, and the shader undoes the
  /// bias by adding `NuE.xyz - 1`. The height goes into alpha, where parallax reads it. An error out of range is
  /// clamped where the SDK's `color_rgba` keeps its low eight bits, but only a far larger loss than either block
  /// format's reaches it.
  ///
  /// `stored_levels` gives the height to store for each level of the source's red channel, which the SDK reads.
  fn pack_companion(
    bump: &RgbaImage,
    mut restored: RgbaImage,
    source: &RgbaImage,
    stored_levels: &[u8; LEVELS],
  ) -> RgbaImage {
    let row_bytes: usize = restored.width() as usize * 4;

    restored
      .par_chunks_mut(row_bytes)
      .zip(bump.par_chunks(row_bytes))
      .zip(source.par_chunks(row_bytes))
      .for_each(|((row, bump), source)| {
        let originals = bump.as_chunks::<4>().0.iter().zip(source.as_chunks::<4>().0);

        for (texel, (original, source)) in row.as_chunks_mut::<4>().0.iter_mut().zip(originals) {
          let error = |channel: usize| {
            Self::clamp_byte(ERROR_BIAS + 2 * (i32::from(original[channel]) - i32::from(texel[channel])) / 3)
          };

          // Reversed again, so the error matches the channels of the normal the shader rebuilds.
          *texel = [error(3), error(2), error(1), stored_levels[usize::from(source[0])]];
        }
      });

    restored
  }

  /// Returns how many texels of `source` have each level in red.
  fn count_levels(source: &RgbaImage) -> [u64; LEVELS] {
    source
      .par_chunks(source.width() as usize * 4)
      .fold(
        || [0; LEVELS],
        |mut counts, row| {
          for texel in row.as_chunks::<4>().0 {
            counts[usize::from(texel[0])] += 1;
          }

          counts
        },
      )
      .reduce(
        || [0; LEVELS],
        |one, other| std::array::from_fn(|level| one[level] + other[level]),
      )
  }

  /// Returns the height to store for each source level, rescaled by the virtual height and centred, for a picture with
  /// `counts` texels of each level.
  ///
  /// Centring makes parallax the same on bright and dark surfaces. The middle is nine parts the mean and one part the
  /// midpoint of the extremes, so a single very bright or dark region moves it little. A rescaled height past 255 is
  /// clamped where the SDK keeps its low eight bits, which wraps the peaks to the floor.
  fn center_levels(counts: &[u64; LEVELS], virtual_height: f32) -> [u8; LEVELS] {
    let scale: f32 = (virtual_height / GenerateBumpOptions::DEFAULT_VIRTUAL_HEIGHT).powf(0.75);
    // A scale above one is softened, so a tall surface does not flatten against the top of the byte range.
    let scale: f32 = if scale > 1.0 { scale.sqrt() } else { scale };
    let scaled: [u8; LEVELS] = std::array::from_fn(|level| Self::quantize_byte((level as f32 * scale + EPS_S).floor()));

    let (mut texels, mut total): (u64, u64) = (0, 0);
    let (mut lowest, mut highest): (u8, u8) = (u8::MAX, 0);

    for (level, count) in scaled.into_iter().zip(*counts).filter(|(_, count)| *count > 0) {
      texels += count;
      total += u64::from(level) * count;
      lowest = lowest.min(level);
      highest = highest.max(level);
    }

    let average: i32 = (total / texels.max(1)) as i32;
    let (lowest, highest): (i32, i32) = (i32::from(lowest), i32::from(highest));
    let median: i32 = (9 * average + (highest - lowest) / 2 + lowest) / 10;

    scaled.map(|level| Self::clamp_byte(i32::from(level) + HEIGHT_CENTER - median))
  }

  /// Truncates a computed level to a byte, clamped at either end.
  fn quantize_byte(value: f32) -> u8 {
    value.clamp(0.0, 255.0) as u8
  }

  /// Clamps a whole value to a byte.
  fn clamp_byte(value: i32) -> u8 {
    value.clamp(0, 255) as u8
  }

  /// Builds the mip chain of one half, which the SDK's `fmt0` gives both.
  fn build_chain(image: RgbaImage, options: &GenerateBumpOptions) -> XrfResult<DdsMipChain> {
    DdsMipChain::build(image, DdsMipmaps::Filtered(options.mip_filter))
  }

  /// Encodes one half in the pair's format.
  fn encode(chain: &DdsMipChain, options: &GenerateBumpOptions) -> XrfResult<DdsFile> {
    DdsEncoding::new(options.format.to_candidate().to_image_format(), options.quality).encode(chain)
  }

  /// Returns the paths of both halves of `bump` in writing order: `<bump>.dds` and `<bump>#.dds`, as `DXTCompressBump`
  /// names them.
  pub fn pair_paths(bump: &Path) -> [PathBuf; 2] {
    [Self::half_path(bump, ""), Self::half_path(bump, COMPANION_SUFFIX)]
  }

  /// Returns the bump a texture binds, `<texture>_bump` without an extension, for [`GenerateBumpOptions::bump`].
  pub fn bump_of(texture: &Path) -> PathBuf {
    Self::half_path(texture, BUMP_SUFFIX).with_extension("")
  }

  /// Returns the path of one half of the pair.
  fn half_path(bump: &Path, suffix: &str) -> PathBuf {
    let name: String = bump
      .file_name()
      .map_or_else(String::new, |name| name.to_string_lossy().into_owned());

    bump.with_file_name(format!("{name}{suffix}.{}", XrayExtension::Dds))
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_dds::{DdsFile, DdsMipFilter, DxgiFormat, Quality};
  use xrf_error::XrfResult;
  use xrf_image::{Rgba, RgbaImage};
  use xrf_job::{JobHandle, JobOutcome};
  use xrf_testing::GeneratedResources;

  use super::{GenerateBumpProcessor, LEVELS};
  use crate::bump::generate_bump_format::GenerateBumpFormat;
  use crate::bump::generate_bump_gloss::GenerateBumpGloss;
  use crate::bump::generate_bump_options::GenerateBumpOptions;
  use crate::bump::generate_bump_result::GenerateBumpResult;

  fn level(size: u32, height: u8) -> RgbaImage {
    RgbaImage::from_pixel(size, size, Rgba([height, height, height, u8::MAX]))
  }

  fn options(case: &str, height: RgbaImage) -> GenerateBumpOptions {
    let texture: PathBuf = GeneratedResources::path(&format!("xrf-texture/bump/{case}"));

    xrf_fs::create_dir_all(texture.parent().expect("case directory")).expect("scratch directory");

    GenerateBumpOptions {
      job: JobHandle::inert(),
      bump: GenerateBumpProcessor::bump_of(&texture),
      height,
      gloss: GenerateBumpGloss::Constant(0.5),
      normal_map: None,
      virtual_height: GenerateBumpOptions::DEFAULT_VIRTUAL_HEIGHT,
      mip_filter: DdsMipFilter::Box,
      format: GenerateBumpFormat::Bc3,
      quality: Quality::Fast,
    }
  }

  /// The height climbs with y, so the normals tilt and every block holds more than one colour.
  fn ramp(size: u32) -> RgbaImage {
    RgbaImage::from_fn(size, size, |_, y| {
      let level: u8 = (y * 256 / size) as u8;

      Rgba([level, level, level, u8::MAX])
    })
  }

  /// Rebuilds the normal as the shader does, `Nu.wzy + (NuE.xyz - 1)`, in eight-bit units.
  fn reconstruct(result: &GenerateBumpResult) -> XrfResult<Vec<[i32; 3]>> {
    let bump: RgbaImage = decode(&result.bump)?;
    let companion: RgbaImage = decode(&result.companion)?;

    Ok(
      bump
        .pixels()
        .zip(companion.pixels())
        .map(|(normal, error)| {
          let [_, green, blue, alpha] = normal.0.map(i32::from);
          let [red, error_green, error_blue, _] = error.0.map(i32::from);

          [alpha + red - 255, blue + error_green - 255, green + error_blue - 255]
        })
        .collect(),
    )
  }

  fn decode(path: &PathBuf) -> XrfResult<RgbaImage> {
    DdsFile::read_from_path(path)?.decode_rgba(0)
  }

  #[test]
  fn refuses_a_height_picture_of_no_texel() {
    for (width, height) in [(0, 8), (8, 0)] {
      let empty: RgbaImage = RgbaImage::new(width, height);

      assert!(GenerateBumpProcessor::generate(&options("empty", empty)).is_err());
    }
  }

  #[test]
  fn a_flat_surface_packs_to_the_values_the_shader_reads_as_up() -> XrfResult {
    // Every block is one colour, so the bytes below are exact. A flat height derives the normal `(0, 0, 1)`.
    let result: GenerateBumpResult = GenerateBumpProcessor::generate(&options("flat", level(8, 128)))?;

    // Gloss in red, then the normal reversed: `x` into alpha, `y` into blue, `z` into green. The gloss is one above the
    // 127 that `0.5` truncates to.
    let bump: [u8; 4] = decode(&result.bump)?.get_pixel(0, 0).0;

    // DXT5 keeps alpha at eight bits, so `x` is exact; 127 is the flat normal of the shipped textures.
    assert_eq!(bump[3], 127);

    // The others are `128, 255, 127` after 5:6:5 rounding.
    assert_eq!([bump[0], bump[1], bump[2]], [132, 255, 123]);

    let companion: [u8; 4] = decode(&result.companion)?.get_pixel(0, 0).0;

    // The plane is 128 everywhere, so its median is 128 and centring moves it one down to 127.
    assert_eq!(companion[3], 127);

    // Only the 5:6:5 rounding was lost, so every error channel is the bias, 128, after the same rounding.
    assert_eq!([companion[0], companion[1], companion[2]], [132, 130, 132]);

    // The shader gets `(127, 123, 255) / 255 + (132, 130, 132) / 255 - 1`, which is `(0.02, -0.008, 0.518)`: straight
    // up at the half scale the packing stores.
    Ok(())
  }

  #[test]
  fn the_companion_carries_the_height_in_alpha_where_parallax_reads_it() -> XrfResult {
    // Two bands of whole 4x4 blocks, so each block's alpha is uniform and survives DXT5 exactly.
    let mut height: RgbaImage = level(8, 64);

    for y in 4..8 {
      for x in 0..8 {
        height.get_pixel_mut(x, y).0 = [192, 192, 192, u8::MAX];
      }
    }

    let result: GenerateBumpResult = GenerateBumpProcessor::generate(&options("bands", height))?;
    let companion: RgbaImage = decode(&result.companion)?;

    // The median of two equal bands is their mean, 128, so both move one down to centre on 127.
    assert_eq!(companion.get_pixel(0, 0).0[3], 63);
    assert_eq!(companion.get_pixel(0, 7).0[3], 191);

    Ok(())
  }

  #[test]
  fn a_height_of_8192_texels_a_side_is_centred_like_a_small_one() {
    // Its levels add up to more than 32 bits hold.
    let mut counts: [u64; LEVELS] = [0; LEVELS];

    counts[200] = 8192 * 8192;

    let stored: [u8; LEVELS] =
      GenerateBumpProcessor::center_levels(&counts, GenerateBumpOptions::DEFAULT_VIRTUAL_HEIGHT);

    assert_eq!(stored[200], 127);
  }

  #[test]
  fn a_taller_virtual_height_stretches_the_stored_relief() -> XrfResult {
    // The rescale is `(virtual / 0.05) ^ 0.75`, softened by a square root above one.
    let mut height: RgbaImage = level(8, 100);

    for y in 4..8 {
      for x in 0..8 {
        height.get_pixel_mut(x, y).0 = [140, 140, 140, u8::MAX];
      }
    }

    let mut taller: GenerateBumpOptions = options("taller", height.clone());

    taller.virtual_height = 0.2;

    let spread = |result: &GenerateBumpResult| -> XrfResult<u8> {
      let companion: RgbaImage = decode(&result.companion)?;

      Ok(companion.get_pixel(0, 7).0[3] - companion.get_pixel(0, 0).0[3])
    };

    let gentle: u8 = spread(&GenerateBumpProcessor::generate(&options("gentle", height))?)?;
    let stretched: u8 = spread(&GenerateBumpProcessor::generate(&taller)?)?;

    // Four times the virtual height scales by about 1.68, so two bands 40 apart end up about 67 apart.
    assert!(
      stretched >= gentle * 3 / 2,
      "expected {gentle} to stretch by half again, got {stretched}"
    );

    Ok(())
  }

  #[test]
  fn the_gloss_power_is_the_mean_of_the_surface_and_names_a_dark_one() -> XrfResult {
    let bright: GenerateBumpResult = GenerateBumpProcessor::generate(&options("bright", level(8, 128)))?;

    // A gloss of `0.5` is stored as the byte 127, so its mean is `127 / 255`.
    assert!(
      (bright.gloss_power - 127.0 / 255.0).abs() < 1e-3,
      "got {}",
      bright.gloss_power
    );
    assert!(!bright.is_gloss_too_dark());

    let mut dark: GenerateBumpOptions = options("dark", level(8, 128));

    dark.gloss = GenerateBumpGloss::Constant(0.05);

    let dark: GenerateBumpResult = GenerateBumpProcessor::generate(&dark)?;

    // A verdict, not a failure: both halves are still written.
    assert!(dark.is_gloss_too_dark());
    assert!(dark.bump.is_file() && dark.companion.is_file());

    Ok(())
  }

  #[test]
  fn the_two_halves_are_named_after_the_texture_they_belong_to() -> XrfResult {
    let result: GenerateBumpResult = GenerateBumpProcessor::generate(&options("naming", level(8, 128)))?;

    assert_eq!(result.bump.file_name().unwrap(), "naming_bump.dds");
    assert_eq!(result.companion.file_name().unwrap(), "naming_bump#.dds");
    assert_eq!(result.mipmap_levels, 4);

    assert_eq!(
      GenerateBumpProcessor::pair_paths(&PathBuf::from("detail/stone"))
        .map(|path| path.file_name().unwrap().to_owned()),
      ["stone.dds", "stone#.dds"].map(std::ffi::OsString::from)
    );

    Ok(())
  }

  #[test]
  fn reads_the_gloss_from_the_heights_own_alpha_as_the_sdk_does() -> XrfResult {
    // The source's alpha holds a gloss of 0x30, stored one above.
    let mut sourced: GenerateBumpOptions =
      options("height_alpha", RgbaImage::from_pixel(8, 8, Rgba([128, 128, 128, 0x30])));

    sourced.gloss = GenerateBumpGloss::HeightAlpha;

    let result: GenerateBumpResult = GenerateBumpProcessor::generate(&sourced)?;

    assert!(
      (result.gloss_power - 48.0 / 255.0).abs() < 1e-6,
      "got {}",
      result.gloss_power
    );

    Ok(())
  }

  #[test]
  fn refuses_a_normal_map_or_gloss_mask_that_does_not_match_the_height() {
    let mut mismatched: GenerateBumpOptions = options("mismatch", level(8, 128));

    mismatched.normal_map = Some(level(4, 128));

    assert!(GenerateBumpProcessor::generate(&mismatched).is_err());

    let mut mismatched: GenerateBumpOptions = options("mismatch_gloss", level(8, 128));

    mismatched.gloss = GenerateBumpGloss::Mask(level(4, 200));

    assert!(GenerateBumpProcessor::generate(&mismatched).is_err());
  }

  #[test]
  fn a_bc7_pair_writes_both_halves_as_bc7() -> XrfResult {
    let mut bc7: GenerateBumpOptions = options("bc7_format", ramp(16));

    bc7.format = GenerateBumpFormat::Bc7;

    let result: GenerateBumpResult = GenerateBumpProcessor::generate(&bc7)?;

    for half in [&result.bump, &result.companion] {
      assert_eq!(
        DdsFile::read_from_path(half)?.metadata().dx10_format,
        Some(DxgiFormat::BC7_UNorm)
      );
    }

    Ok(())
  }

  #[test]
  fn a_bc7_pair_measures_its_error_plane_against_bc7() -> XrfResult {
    // BC7 stores one colour per block without 5:6:5 rounding, so the error plane is the bias alone.
    let mut flat: GenerateBumpOptions = options("bc7_flat", level(8, 128));

    flat.format = GenerateBumpFormat::Bc7;

    let companion: [u8; 4] = decode(&GenerateBumpProcessor::generate(&flat)?.companion)?
      .get_pixel(0, 0)
      .0;

    assert_eq!([companion[0], companion[1], companion[2]], [128, 128, 128]);

    // BC7 can round alpha by one, where DXT5 keeps a uniform block exact.
    assert!(companion[3].abs_diff(127) <= 1, "got height {}", companion[3]);

    Ok(())
  }

  #[test]
  fn a_bc7_pair_rebuilds_the_same_normals_as_a_dxt5_pair() -> XrfResult {
    let dxt5: GenerateBumpResult = GenerateBumpProcessor::generate(&options("ramp_dxt5", ramp(16)))?;
    let mut bc7: GenerateBumpOptions = options("ramp_bc7", ramp(16));

    bc7.format = GenerateBumpFormat::Bc7;

    let bc7: GenerateBumpResult = GenerateBumpProcessor::generate(&bc7)?;

    // Each pair corrects its own loss, so both rebuild the same normal to within the third of DXT5's loss that the
    // two-thirds scale leaves, plus the plane's own 5:6:5 rounding.
    let tolerance: i32 = 6;

    for (texel, (dxt5, bc7)) in reconstruct(&dxt5)?.iter().zip(reconstruct(&bc7)?).enumerate() {
      for channel in 0..3 {
        assert!(
          (dxt5[channel] - bc7[channel]).abs() <= tolerance,
          "texel {texel} channel {channel}: DXT5 rebuilds {dxt5:?} and BC7 {bc7:?}"
        );
      }
    }

    assert_ne!(
      decode(&dxt5.companion)?
        .pixels()
        .map(|it| [it.0[0], it.0[1], it.0[2]])
        .collect::<Vec<_>>(),
      decode(&bc7.companion)?
        .pixels()
        .map(|it| [it.0[0], it.0[1], it.0[2]])
        .collect::<Vec<_>>()
    );

    Ok(())
  }

  #[test]
  fn a_generation_asked_to_stop_leaves_neither_half() -> XrfResult {
    // Both halves are encoded before either is written, so stopping never leaves a `_bump` without its `_bump#`.
    let stopped: GenerateBumpOptions = options("stopped", level(16, 128));

    stopped.job.cancel();

    let result: GenerateBumpResult = GenerateBumpProcessor::generate(&stopped)?;

    assert_eq!(result.outcome, JobOutcome::Cancelled);
    assert!(!result.bump.exists() && !result.companion.exists());
    assert!(
      result.gloss_power > 0.0,
      "expect the gloss it did measure to be reported, since a dark mask is worth saying even about a stopped run"
    );

    Ok(())
  }
}
