use xrf_dds::{DdsFile, DdsMetadata};
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::height_field::HeightField;

/// Texels a side a derived height is integrated at most, the bump read at its largest level within it, so a load spends
/// a fraction of a second on one rather than seconds.
const DERIVED_HEIGHT_MOST: u32 = 2048;

impl DecodedTexture {
  /// The heights a tiling bump's normals integrate to (`height_field`), as a texture of one channel from nought to one
  /// about a half, its mips averaged down to a texel: read at the bump's largest level within `DERIVED_HEIGHT_MOST`
  /// texels a side, `dropped` levels below that, as a texture quality drops them. The normal is a bump's `.wzy`.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse or decode, or one whose sides are not powers of two.
  pub(crate) fn from_bump_heights(bytes: &[u8], dropped: u32) -> XrfResult<Self> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let metadata: DdsMetadata = file.metadata();
    let levels: u32 = metadata
      .mipmap_levels
      .clamp(1, Self::get_chain_length(metadata.width, metadata.height));
    let largest: u32 = metadata.width.max(metadata.height);
    let within: u32 = largest.div_ceil(DERIVED_HEIGHT_MOST).max(1).ilog2();
    let level: u32 = (within + dropped).min(levels - 1);
    let image = file.decode_rgba(level)?;
    let (width, height): (u32, u32) = (image.width(), image.height());

    if !width.is_power_of_two() || !height.is_power_of_two() {
      return Err(XrfError::invalid(format!(
        "A bump of {width} by {height} texels has no height derived from it"
      )));
    }

    let normals: Vec<[f32; 3]> = image
      .as_raw()
      .par_chunks_exact(4)
      .map(|texel| {
        let unit = |channel: u8| f32::from(channel) / 255.0 * 2.0 - 1.0;

        [unit(texel[3]), unit(texel[2]), unit(texel[1])]
      })
      .collect();
    let heights: Vec<f32> = HeightField::normalize_heights(&HeightField::integrate_normals(
      width as usize,
      height as usize,
      &normals,
      (
        HeightField::BUMP_LOW_CUT,
        width.max(height) as f32 / HeightField::BUMP_GRAIN_TEXELS,
      ),
    ));

    Ok(Self::from_heights(width, height, heights))
  }

  /// Heights from nought to one as a texture of one channel, each mip the average of the four texels above it.
  pub(crate) fn from_heights(width: u32, height: u32, heights: Vec<f32>) -> Self {
    let mut levels: Vec<Vec<u8>> = Vec::new();
    let (mut level_width, mut level_height, mut level): (u32, u32, Vec<f32>) = (width, height, heights);

    loop {
      levels.push(
        level
          .iter()
          .map(|it| (it.clamp(0.0, 1.0) * 255.0).round() as u8)
          .collect(),
      );

      if level_width == 1 && level_height == 1 {
        break;
      }

      let (next_width, next_height): (u32, u32) = ((level_width / 2).max(1), (level_height / 2).max(1));
      let at =
        |column: u32, row: u32| level[(row.min(level_height - 1) * level_width + column.min(level_width - 1)) as usize];

      level = (0..next_width * next_height)
        .map(|index| {
          let (column, row): (u32, u32) = ((index % next_width) * 2, (index / next_width) * 2);

          (at(column, row) + at(column + 1, row) + at(column, row + 1) + at(column + 1, row + 1)) * 0.25
        })
        .collect();
      (level_width, level_height) = (next_width, next_height);
    }

    Self {
      format: wgpu::TextureFormat::R8Unorm,
      width,
      height,
      layers: 1,
      is_volume: false,
      levels,
      layout: String::from("derived height"),
      is_expanded: false,
    }
  }
}
