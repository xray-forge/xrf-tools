use xrf_cache::DerivedDataKey;
use xrf_dds::{DdsEncoding, DdsFile, DdsMetadata, DdsMipChain, ImageFormat, Quality};
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::diffuse_alpha::DiffuseAlpha;

/// Coverage below which a texel has no colour of its own and takes the coarser level's.
const LEAST_COVERAGE: f32 = 1.0 / 512.0;

impl DecodedTexture {
  /// Revision of the rebuild, part of every cached diffuse's key. Raise it with any change to the result.
  pub(crate) const DERIVED_DIFFUSE_REVISION: u32 = 3;

  /// Layout of a rebuilt diffuse. BC7 keeps the colour under a cut texel, where BC1's cut-out mode writes black, and
  /// takes a byte a texel, twice BC1's size.
  const DIFFUSE_LAYOUT: ImageFormat = ImageFormat::BC7RgbaUnorm;

  /// Returns the cache key of a file's diffuse rebuilt for `alpha`, `dropped` levels below its largest: the revision,
  /// the dropped levels and the file's content.
  pub(crate) fn get_cached_diffuse_key(bytes: &[u8], dropped: u32, alpha: DiffuseAlpha) -> DerivedDataKey {
    DerivedDataKey::of(
      alpha.get_bucket(),
      &[
        &Self::DERIVED_DIFFUSE_REVISION.to_le_bytes(),
        &dropped.to_le_bytes(),
        bytes,
      ],
    )
  }

  /// Rebuilds the colour of a diffuse whose `alpha` cuts or blends it, starting `dropped` levels below its largest, as
  /// a BC7 DDS file for `from_dds`.
  ///
  /// Compressors average the black of cut texels into the smaller levels, which darkens them, and BC1 stores every cut
  /// texel black, which filtering shows as a dark outline. Here each level averages only its solid texels, weighted by
  /// coverage, and a cut texel takes its coarser level's colour.
  ///
  /// Each level keeps the coverage its file ships. A cut-out level with one-bit alpha gets a smooth outline
  /// (`smooth_cut_out_edge`); a graded or blended alpha stays as shipped. Returns `None` when the largest kept level
  /// cuts no texel, so the file is drawn as shipped.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse or decode, or levels the encoder refuses.
  pub(crate) fn rebuild_diffuse(bytes: &[u8], dropped: u32, alpha: DiffuseAlpha) -> XrfResult<Option<Vec<u8>>> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let metadata: DdsMetadata = file.metadata();
    let shipped: u32 = metadata
      .mipmap_levels
      .clamp(1, Self::get_chain_length(metadata.width, metadata.height));
    let top: u32 = dropped.min(shipped - 1);
    let mut images: Vec<RgbaImage> = (top..shipped)
      .map(|level| file.decode_rgba(level))
      .collect::<XrfResult<Vec<_>>>()?;
    let (width, height): (u32, u32) = images[0].dimensions();

    if images[0].pixels().all(|texel| Self::is_covered(texel.0[3])) {
      return Ok(None);
    }

    // Summed down to one texel whatever the file ships, so every cut texel finds a colour.
    let coverage: Vec<Vec<[f32; 4]>> = Self::sum_coverage(
      width,
      height,
      images[0].as_raw(),
      Self::get_chain_length(width, height) as usize,
    );
    let colours: Vec<Vec<[f32; 3]>> = Self::fill_colours(width, height, &coverage);
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;

    for (level, image) in images.iter_mut().enumerate() {
      let texels: &mut [[u8; 4]] = image.as_chunks_mut::<4>().0;

      if level > 0 && colours[level].len() != texels.len() {
        return Err(XrfError::invalid(format!(
          "Level {level} of a {width}x{height} cut-out holds {} texels, not the {} of half the one above",
          texels.len(),
          colours[level].len()
        )));
      }

      for (index, texel) in texels.iter_mut().enumerate() {
        let rgb: [f32; 3] = if level > 0 {
          colours[level][index]
        } else if Self::is_covered(texel[3]) {
          continue;
        } else {
          Self::get_coarser_colour(&colours, width, height, 0, width, index)
        };

        texel[..3].copy_from_slice(&rgb.map(byte));
      }

      if alpha == DiffuseAlpha::CutOut && Self::is_one_bit(image) {
        Self::smooth_cut_out_edge(image);
      }
    }

    DdsEncoding::new(Self::DIFFUSE_LAYOUT, Quality::Fast)
      .encode(&DdsMipChain::from_levels(images)?)?
      .write_to_bytes()
      .map(Some)
  }

  /// Returns whether a texel of this alpha keeps its own colour.
  fn is_covered(alpha: u8) -> bool {
    f32::from(alpha) / 255.0 >= LEAST_COVERAGE
  }

  /// Sums coverage-weighted colour and coverage of each level from the one above, `count` levels down from `top`'s
  /// texels.
  ///
  /// The first level is left empty, since the largest keeps its own colour. The second is summed from bytes, so a large
  /// atlas's top is never held in floats.
  fn sum_coverage(width: u32, height: u32, top: &[u8], count: usize) -> Vec<Vec<[f32; 4]>> {
    let weighed = |index: usize| -> [f32; 4] {
      let texel: &[u8] = &top[index * 4..][..4];
      let alpha: f32 = f32::from(texel[3]) / 255.0;
      let channel = |at: usize| f32::from(texel[at]) / 255.0 * alpha;

      [channel(0), channel(1), channel(2), alpha]
    };
    let mut levels: Vec<Vec<[f32; 4]>> = vec![Vec::new()];

    for level in 1..count as u32 {
      let (above_width, above_height): (u32, u32) = ((width >> (level - 1)).max(1), (height >> (level - 1)).max(1));
      let (level_width, level_height): (u32, u32) = ((width >> level).max(1), (height >> level).max(1));
      let above: &[[f32; 4]] = &levels[level as usize - 1];
      let at = |column: u32, row: u32| -> [f32; 4] {
        let index: usize = (row.min(above_height - 1) * above_width + column.min(above_width - 1)) as usize;

        if level == 1 { weighed(index) } else { above[index] }
      };
      let next: Vec<[f32; 4]> = (0..level_width * level_height)
        .map(|index| {
          let (column, row): (u32, u32) = ((index % level_width) * 2, (index / level_width) * 2);
          let four: [[f32; 4]; 4] = [
            at(column, row),
            at(column + 1, row),
            at(column, row + 1),
            at(column + 1, row + 1),
          ];

          std::array::from_fn(|channel| four.iter().map(|it| it[channel]).sum::<f32>() * 0.25)
        })
        .collect();

      levels.push(next);
    }

    levels
  }

  /// Returns the colour of every level below the largest, with the first left empty: summed colour over summed
  /// coverage, or the coarser level's colour for a texel without coverage. Empty texels of the smallest level are
  /// black.
  fn fill_colours(width: u32, height: u32, coverage: &[Vec<[f32; 4]>]) -> Vec<Vec<[f32; 3]>> {
    let mut colours: Vec<Vec<[f32; 3]>> = vec![Vec::new(); coverage.len()];

    for level in (1..coverage.len()).rev() {
      let level_width: u32 = (width >> level).max(1);
      let filled: Vec<[f32; 3]> = coverage[level]
        .iter()
        .enumerate()
        .map(|(index, sum)| {
          if sum[3] >= LEAST_COVERAGE {
            [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]]
          } else {
            Self::get_coarser_colour(&colours, width, height, level, level_width, index)
          }
        })
        .collect();

      colours[level] = filled;
    }

    colours
  }

  /// Returns the colour of the coarser texel that texel `index` of `level`, `level_width` texels wide, falls in; black
  /// in the smallest level.
  fn get_coarser_colour(
    colours: &[Vec<[f32; 3]>],
    width: u32,
    height: u32,
    level: usize,
    level_width: u32,
    index: usize,
  ) -> [f32; 3] {
    let Some(coarser) = colours.get(level + 1).filter(|it| !it.is_empty()) else {
      return [0.0; 3];
    };
    let (coarser_width, coarser_height): (u32, u32) = ((width >> (level + 1)).max(1), (height >> (level + 1)).max(1));
    let (column, row): (u32, u32) = ((index as u32 % level_width) / 2, (index as u32 / level_width) / 2);

    coarser[(row.min(coarser_height - 1) * coarser_width + column.min(coarser_width - 1)) as usize]
  }
}
