use std::path::PathBuf;

use xray_thm::{
  ThmBumpChunk, ThmFile, ThmFormat, ThmMipFilter, ThmTextureFlag, ThmTextureFlags, ThmTextureParamChunk, ThmTextureType,
};
use xrf_dds::{DdsFile, DdsMipFilter, Quality};
use xrf_error::XrfResult;
use xrf_image::{Rgba, RgbaImage};
use xrf_testing::GeneratedResources;
use xrf_texture::{
  BuildTextureBumpPair, BuildTextureRecipe, GenerateBumpFormat, GenerateBumpOptions, TextureDiskWriter,
};

use crate::build::{
  BuildThmTextureNormalMap, BuildThmTextureOmission, BuildThmTextureOptions, BuildThmTextureProcessor,
  BuildThmTextureRecipe, BuildThmTextureResult,
};

fn descriptor(format: ThmFormat, flags: &[ThmTextureFlag], mip_filter: ThmMipFilter) -> ThmFile {
  let mut file: ThmFile = ThmFile::new_texture();
  // Flags start empty, because the SDK's defaults already set mip map generation and colour dithering.
  let mut param: ThmTextureParamChunk = ThmTextureParamChunk {
    format,
    mip_filter,
    flags: ThmTextureFlags::none(),
    ..ThmTextureParamChunk::default()
  };

  for flag in flags {
    param.flags.set(*flag, true);
  }

  file.texture_param = Some(param);
  file
}

fn options(case: &str, descriptor: ThmFile, source: RgbaImage) -> BuildThmTextureOptions {
  let destination: PathBuf = GeneratedResources::path(&format!("xray-texture-build/build/{case}.dds"));

  xrf_fs::create_dir_all(destination.parent().expect("case directory")).expect("scratch directory");

  BuildThmTextureOptions {
    destination,
    source,
    descriptor,
    normal_map: None,
    quality: Quality::Fast,
  }
}

fn build(options: BuildThmTextureOptions) -> XrfResult<BuildThmTextureResult> {
  let mut writer: TextureDiskWriter = TextureDiskWriter::default();
  let result: BuildThmTextureResult = BuildThmTextureProcessor::build_into(options, &mut writer)?;

  writer.publish()?;

  Ok(result)
}

fn bump_descriptor(normal_map: Option<&str>) -> ThmFile {
  let mut bump: ThmFile = descriptor(ThmFormat::A8, &[], ThmMipFilter::Advanced);

  bump.texture_type = Some(ThmTextureType::BumpMap);
  bump.ext_normal_map_name = normal_map.map(str::to_owned);
  bump
}

fn normal_map(size: u32) -> BuildThmTextureNormalMap {
  let mut descriptor: ThmFile = descriptor(ThmFormat::Rgba, &[], ThmMipFilter::Box);

  descriptor.texture_type = Some(ThmTextureType::NormalMap);

  BuildThmTextureNormalMap {
    descriptor,
    image: RgbaImage::from_pixel(size, size, Rgba([128, 128, 255, 255])),
  }
}

fn translucent(size: u32) -> RgbaImage {
  RgbaImage::from_fn(size, size, |x, _| {
    Rgba([200, 100, 50, if x < size / 2 { 0 } else { u8::MAX }])
  })
}

fn translucent_strip(size: u32) -> RgbaImage {
  let face: RgbaImage = translucent(size);

  RgbaImage::from_fn(size * 6, size, |x, y| *face.get_pixel(x % size, y))
}

#[test]
fn writes_the_layout_and_the_chain_the_descriptor_asks_for() -> XrfResult {
  let built: BuildThmTextureResult = build(options(
    "dxt5_chain",
    descriptor(
      ThmFormat::Dxt5,
      &[ThmTextureFlag::GenerateMipMaps],
      ThmMipFilter::Kaiser,
    ),
    translucent(16),
  ))?;

  assert_eq!((built.texture.width, built.texture.height), (16, 16));
  assert_eq!(built.texture.mipmap_levels, 5);
  assert!(built.omissions.is_empty(), "got {:?}", built.omissions);

  let written = DdsFile::read_from_path(&built.texture.destination)?.metadata();

  assert_eq!(written.mipmap_levels, 5);
  assert_eq!((written.width, written.height), (16, 16));

  Ok(())
}

#[test]
fn a_descriptor_without_mipmaps_writes_only_the_base() -> XrfResult {
  let built: BuildThmTextureResult = build(options(
    "flat",
    descriptor(ThmFormat::Dxt5, &[], ThmMipFilter::Box),
    translucent(16),
  ))?;

  assert_eq!(built.texture.mipmap_levels, 1);

  Ok(())
}

#[test]
fn dxt1_comes_back_opaque_and_its_alpha_bearing_twin_cut_out() -> XrfResult {
  // `tfDXT1` has no alpha, and BC1 here writes none.
  let opaque: BuildThmTextureResult = build(options(
    "dxt1",
    descriptor(ThmFormat::Dxt1, &[], ThmMipFilter::Box),
    translucent(16),
  ))?;

  assert_eq!(
    DdsFile::read_from_path(&opaque.texture.destination)?
      .decode_rgba(0)?
      .get_pixel(0, 0)
      .0[3],
    u8::MAX
  );

  // `tfADXT1` cuts the transparent texels out with BC1's one bit of alpha.
  let cut_out: BuildThmTextureResult = build(options(
    "dxt1a",
    descriptor(ThmFormat::Dxt1Alpha, &[], ThmMipFilter::Box),
    translucent(16),
  ))?;

  assert_eq!(
    DdsFile::read_from_path(&cut_out.texture.destination)?
      .decode_rgba(0)?
      .get_pixel(0, 0)
      .0[3],
    0
  );

  Ok(())
}

#[test]
fn names_every_recipe_field_it_does_not_carry_out() -> XrfResult {
  // Only the border is listed: the fade is applied, and nvDXT never dithers the formats written here.
  let built: BuildThmTextureResult = build(options(
    "omissions",
    descriptor(
      ThmFormat::Dxt5,
      &[
        ThmTextureFlag::GenerateMipMaps,
        ThmTextureFlag::DitherColor,
        ThmTextureFlag::FadeToColor,
        ThmTextureFlag::ColorBorder,
      ],
      ThmMipFilter::Kaiser,
    ),
    translucent(16),
  ))?;

  assert_eq!(built.omissions, vec![BuildThmTextureOmission::ColorBorder]);

  Ok(())
}

#[test]
fn fades_a_chain_the_filter_reduces_as_nvdxt_does() -> XrfResult {
  // White faded fully to black from the second level: the first level keeps its colour, and alpha is untouched.
  let mut faded: ThmFile = descriptor(
    ThmFormat::Rgba,
    &[ThmTextureFlag::GenerateMipMaps, ThmTextureFlag::FadeToColor],
    ThmMipFilter::Kaiser,
  );
  let param: &mut ThmTextureParamChunk = faded.texture_param.as_mut().expect("descriptor parameters");

  param.fade_amount = 100;
  faded.fade_delay = Some(2);

  let built: BuildThmTextureResult = build(options(
    "faded_kaiser",
    faded,
    RgbaImage::from_pixel(16, 16, Rgba([255, 255, 255, 200])),
  ))?;
  let written: DdsFile = DdsFile::read_from_path(&built.texture.destination)?;

  assert!(built.omissions.is_empty(), "got {:?}", built.omissions);
  assert_eq!(written.decode_rgba(1)?.get_pixel(0, 0).0, [255, 255, 255, 200]);
  assert_eq!(written.decode_rgba(2)?.get_pixel(0, 0).0, [0, 0, 0, 200]);
  assert_eq!(written.decode_rgba(4)?.get_pixel(0, 0).0, [0, 0, 0, 200]);

  Ok(())
}

#[test]
fn the_advanced_filter_fades_as_the_sdk_does_and_leaves_nothing_out() -> XrfResult {
  // The SDK reduces this chain itself, fade included, so nothing is left out.
  let built: BuildThmTextureResult = build(options(
    "advanced",
    descriptor(
      ThmFormat::Dxt5,
      &[
        ThmTextureFlag::GenerateMipMaps,
        ThmTextureFlag::DitherColor,
        ThmTextureFlag::FadeToColor,
      ],
      ThmMipFilter::Advanced,
    ),
    translucent(16),
  ))?;

  assert!(built.omissions.is_empty(), "got {:?}", built.omissions);
  assert_eq!(built.texture.mipmap_levels, 5);

  Ok(())
}

#[test]
fn writes_a_cube_from_six_faces_side_by_side() -> XrfResult {
  let mut cube: ThmFile = descriptor(ThmFormat::Rgba, &[], ThmMipFilter::Box);

  cube.texture_type = Some(ThmTextureType::CubeMap);

  let built: BuildThmTextureResult = build(options("cube", cube.clone(), translucent_strip(4)))?;
  let written = DdsFile::read_from_path(&built.texture.destination)?.metadata();

  assert!(written.is_cubemap);
  assert_eq!((written.width, written.height), (4, 4));
  assert_eq!(written.data_size, 6 * 4 * 4 * 4, "six faces of sixteen RGBA texels");
  assert_eq!(
    (built.texture.width, built.texture.height),
    (24, 4),
    "the descriptor records the strip it was built from"
  );
  assert!(build(options("not_a_cube", cube, translucent(16))).is_err());

  Ok(())
}

#[test]
fn builds_a_bump_descriptor_as_its_pair_with_the_gloss_from_the_source_alpha() -> XrfResult {
  // A plain build refuses this format and reduces this filter itself, but `DXTCompressBump` reads neither.
  let source: RgbaImage = RgbaImage::from_pixel(16, 16, Rgba([128, 128, 128, 0x40]));
  let built: BuildThmTextureResult = build(options("stone_bump", bump_descriptor(None), source))?;
  let pair = built.texture.bump.as_ref().expect("a bump descriptor builds a pair");

  assert_eq!(built.texture.destination.file_name().unwrap(), "stone_bump.dds");
  assert_eq!(pair.companion.file_name().unwrap(), "stone_bump#.dds");
  assert!(pair.companion.is_file());
  assert!(
    (pair.gloss_power - 64.0 / 255.0).abs() < 1e-6,
    "got {}",
    pair.gloss_power
  );
  assert!(built.omissions.is_empty());
  assert_eq!(built.texture.mipmap_levels, 5);

  Ok(())
}

#[test]
fn reads_only_the_virtual_height_and_the_normal_map_name_of_a_bump_descriptor() -> XrfResult {
  // An empty name is no name.
  let mut bump: ThmFile = bump_descriptor(Some(""));

  bump.bump = Some(ThmBumpChunk {
    virtual_height: 0.2,
    ..ThmBumpChunk::default()
  });

  assert_eq!(
    BuildThmTextureRecipe::of(&bump)?,
    BuildThmTextureRecipe {
      recipe: BuildTextureRecipe::BumpPair(BuildTextureBumpPair {
        virtual_height: 0.2,
        mip_filter: DdsMipFilter::Box,
        format: GenerateBumpFormat::Bc3,
      }),
      normal_map_name: None,
      omissions: Vec::new(),
    }
  );

  Ok(())
}

#[test]
fn takes_the_external_normal_map_a_bump_descriptor_names_as_the_sdk_does() -> XrfResult {
  let named: ThmFile = bump_descriptor(Some("stone\\stone_nmap"));
  let mut given: BuildThmTextureOptions = options("named_bump", named.clone(), translucent(16));

  given.normal_map = Some(normal_map(16));

  assert!(build(given)?.texture.bump.is_some());

  // The map is named and not given, given and not named, or one the SDK refuses.
  assert!(build(options("named_missing", named.clone(), translucent(16))).is_err());

  let mut unnamed: BuildThmTextureOptions = options("unnamed_bump", bump_descriptor(None), translucent(16));

  unnamed.normal_map = Some(normal_map(16));

  assert!(build(unnamed).is_err());

  let mut mistyped: BuildThmTextureNormalMap = normal_map(16);
  let mut compressed: BuildThmTextureNormalMap = normal_map(16);

  mistyped.descriptor.texture_type = Some(ThmTextureType::Image);
  compressed.descriptor.texture_param = descriptor(ThmFormat::Dxt5, &[], ThmMipFilter::Box).texture_param;

  for refused in [normal_map(8), mistyped, compressed] {
    let mut given: BuildThmTextureOptions = options("refused_bump", named.clone(), translucent(16));

    given.normal_map = Some(refused);

    assert!(build(given).is_err());
  }

  let mut image: BuildThmTextureOptions = options(
    "image_with_normals",
    descriptor(ThmFormat::Dxt5, &[], ThmMipFilter::Box),
    translucent(16),
  );

  image.normal_map = Some(normal_map(16));

  assert!(build(image).is_err());

  Ok(())
}

#[test]
fn refuses_a_format_it_cannot_write_rather_than_substituting_one() {
  // Shipped descriptors do name `tfA8`; BC3 in its place would load but would not be the texture described.
  let refused = build(options(
    "unsupported",
    descriptor(ThmFormat::A8, &[], ThmMipFilter::Box),
    translucent(16),
  ));

  assert!(refused.is_err());
}

#[test]
fn the_default_virtual_height_is_the_sdks() {
  assert_eq!(
    ThmBumpChunk::DEFAULT_VIRTUAL_HEIGHT.to_bits(),
    GenerateBumpOptions::DEFAULT_VIRTUAL_HEIGHT.to_bits()
  );
}
