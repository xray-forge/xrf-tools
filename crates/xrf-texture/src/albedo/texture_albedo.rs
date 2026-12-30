use serde::Serialize;
use xrf_dds::DdsFile;
use xrf_error::XrfResult;
use xrf_image::RgbaImage;
use xrf_math::{luminance, srgb_decoded};

use crate::albedo::AlbedoVerdict;

/// Albedo statistics of a diffuse texture, in the linear values the renderer lights, over the texels a surface draws.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureAlbedo {
  /// Width in texels of the measured mip level.
  pub width: u32,
  pub height: u32,
  /// Number of texels measured: all of them, or those a cut-out's alpha test keeps.
  pub texels: u32,
  /// Mean linear colour.
  pub mean: [f64; 3],
  /// 5th percentile of the linear luminance.
  pub low: f64,
  /// Median linear luminance, which the verdict judges.
  pub median: f64,
  /// 95th percentile of the linear luminance.
  pub high: f64,
  /// Share of texels darker than [`AlbedoVerdict::FLOOR`].
  pub dark_share: f64,
  /// Share of texels brighter than [`AlbedoVerdict::CEILING`].
  pub bright_share: f64,
  /// Stops between the brighter and the darker tenth of the texture's cells, each an eighth of a side.
  ///
  /// Large-scale painted light and shade widen it, and so does an atlas of unlike materials.
  pub coarse_spread: f64,
  pub verdict: AlbedoVerdict,
}

impl TextureAlbedo {
  /// Longest side in texels of the measured level; a coarser level gives the same statistics for less decoding.
  pub const MEASURED_SIDE: u32 = 512;
  /// Cells along each side for the coarse spread.
  pub const CELLS: u32 = 8;

  /// Measures a texture at its largest level within [`Self::MEASURED_SIDE`], or returns `None` when no texel passes the
  /// alpha test.
  ///
  /// # Errors
  ///
  /// Returns an error when the level does not decode.
  pub fn read(file: &DdsFile, alpha_reference: Option<u8>) -> XrfResult<Option<Self>> {
    let level: u32 = file.metadata().get_level_within(Self::MEASURED_SIDE);

    Ok(Self::measure(&file.decode_rgba(level)?, alpha_reference))
  }

  /// Measures decoded texels, skipping those whose alpha is below `alpha_reference`, or returns `None` when none is
  /// left.
  ///
  /// Channels decode in `f32`, as the renderer decodes a colour texture; statistics are taken in `f64`.
  pub fn measure(image: &RgbaImage, alpha_reference: Option<u8>) -> Option<Self> {
    let decode: [f32; 256] = std::array::from_fn(|value| srgb_decoded(value as f32 / 255.0));
    let (width, height): (u32, u32) = image.dimensions();
    let (columns, rows): (u32, u32) = (Self::CELLS.min(width), Self::CELLS.min(height));
    let mut cells: Vec<(f64, u32)> = vec![(0.0, 0); (columns * rows) as usize];
    let mut luminances: Vec<f32> = Vec::with_capacity((width * height) as usize);
    let mut sum: [f64; 3] = [0.0; 3];

    for (x, y, texel) in image.enumerate_pixels() {
      if alpha_reference.is_some_and(|reference| texel[3] < reference) {
        continue;
      }

      let colour: [f32; 3] = [
        decode[texel[0] as usize],
        decode[texel[1] as usize],
        decode[texel[2] as usize],
      ];
      let luminance: f32 = luminance(colour);
      let cell: &mut (f64, u32) = &mut cells[(y * rows / height * columns + x * columns / width) as usize];

      for (total, channel) in sum.iter_mut().zip(colour) {
        *total += f64::from(channel);
      }

      cell.0 += f64::from(luminance);
      cell.1 += 1;
      luminances.push(luminance);
    }

    if luminances.is_empty() {
      return None;
    }

    let texels: usize = luminances.len();
    let dark: usize = luminances
      .iter()
      .filter(|it| f64::from(**it) < AlbedoVerdict::FLOOR)
      .count();
    let bright: usize = luminances
      .iter()
      .filter(|it| f64::from(**it) > AlbedoVerdict::CEILING)
      .count();

    luminances.sort_unstable_by(f32::total_cmp);

    let at = |share: f64| f64::from(luminances[((texels - 1) as f64 * share).round() as usize]);
    let median: f64 = at(0.5);

    Some(Self {
      width,
      height,
      texels: texels as u32,
      mean: sum.map(|total| total / texels as f64),
      low: at(0.05),
      median,
      high: at(0.95),
      dark_share: dark as f64 / texels as f64,
      bright_share: bright as f64 / texels as f64,
      coarse_spread: Self::spread_of(&cells, width * height / (columns * rows)),
      verdict: AlbedoVerdict::of(median),
    })
  }

  /// Returns the stops between the brighter and the darker tenth of the cells at least a quarter covered, or zero for
  /// fewer than four such cells.
  fn spread_of(cells: &[(f64, u32)], cell_texels: u32) -> f64 {
    let mut means: Vec<f64> = cells
      .iter()
      .filter(|(_, count)| *count * 4 >= cell_texels.max(1))
      .map(|(total, count)| total / f64::from(*count))
      .collect();

    if means.len() < 4 {
      return 0.0;
    }

    means.sort_unstable_by(f64::total_cmp);

    let at = |share: f64| means[((means.len() - 1) as f64 * share).round() as usize];

    (at(0.9).max(1e-4) / at(0.1).max(1e-4)).log2()
  }
}
