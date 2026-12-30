use xrf_image::{Rgba, RgbaImage};
use xrf_job::parallel::prelude::*;

use crate::bump::bump_normal_cache::BumpNormalCache;
use crate::bump::grey_plane::GreyPlane;

/// Derivation of a bump's stored normals from a height plane: `ConvertAlphaToNormalMap_4x` and `CalculateNormalMap`
/// (`xray/trunk/xrDXT/NormalMapGen.cpp`).
pub(crate) struct BumpNormalMap;

impl BumpNormalMap {
  /// Factor the SDK applies to the virtual height before differentiating.
  ///
  /// Its source has two other factors commented out, for the 3x3 kernel and a gentler 4x one.
  const HEIGHT_SCALE: f32 = 200.0;

  /// Fewest rows per worker, so that its cache is worth filling.
  const ROWS_MIN: usize = 8;

  /// Derives the packed normal of every texel of `height`.
  ///
  /// The slope along each axis is half the difference between the two neighbours. Neighbours wrap to the opposite edge,
  /// as the SDK's `wrap` does, so a tiling texture has no seam. Each kernel is summed in the convolver's order.
  ///
  /// Rows run in parallel, each worker with its own cache.
  pub(crate) fn derive(height: &GreyPlane, virtual_height: f32) -> RgbaImage {
    let scale: f32 = virtual_height * Self::HEIGHT_SCALE;
    let mut normals: RgbaImage = RgbaImage::new(height.width, height.height);
    let row_length: usize = height.width as usize * 4;

    normals
      .par_chunks_mut(row_length)
      .zip(0..height.height)
      .with_min_len(Self::ROWS_MIN)
      .for_each_init(BumpNormalCache::new, |cache, (row, y)| {
        let y: i64 = i64::from(y);
        let rows: [&[u8]; 3] = [
          height.get_row_wrapped(y - 1),
          height.get_row_wrapped(y),
          height.get_row_wrapped(y + 1),
        ];

        for (pixel, x) in row.as_chunks_mut::<4>().0.iter_mut().zip(0..height.width as usize) {
          *pixel = Self::normal_at(rows, x, scale, cache).0;
        }
      });

    normals
  }

  /// Returns the packed normal at column `x` of the middle row; `rows` are the ones above, at and below it.
  fn normal_at([above, row, below]: [&[u8]; 3], x: usize, scale: f32, cache: &mut BumpNormalCache) -> Rgba<u8> {
    // The columns on either side, wrapped without a division.
    let left: usize = if x == 0 { row.len() - 1 } else { x - 1 };
    let right: usize = if x + 1 == row.len() { 0 } else { x + 1 };
    let level = |row: &[u8], column: usize| GreyPlane::normalize_byte(row[column]);
    let du: f32 = (level(row, left) * -0.5 + level(row, right) * 0.5) * scale;
    // The v kernel reads the row below as positive, which gives the normal the handedness of the packed pair.
    let dv: f32 = (level(below, x) * 0.5 + level(above, x) * -0.5) * scale;
    let [red, green, blue] = cache.get_packed(du, dv);

    // Alpha is filled later, when the gloss reversal moves the normal's red into it.
    Rgba([red, green, blue, 0])
  }
}

#[cfg(test)]
mod tests {
  use xrf_image::{Rgba, RgbaImage};

  use super::BumpNormalMap;
  use crate::bump::grey_plane::GreyPlane;

  fn plane(width: u32, height: u32, value: impl Fn(u32, u32) -> u8) -> GreyPlane {
    GreyPlane::from_rgb_average(&RgbaImage::from_fn(width, height, |x, y| {
      let level: u8 = value(x, y);

      Rgba([level, level, level, 0])
    }))
  }

  #[test]
  fn a_flat_height_answers_straight_up() {
    // Every normal is `(0, 0, 1)`, which packs to the 127 the shipped textures use.
    let normals: RgbaImage = BumpNormalMap::derive(&plane(4, 4, |_, _| 128), 0.05);

    assert!(
      normals.pixels().all(|pixel| pixel.0[..3] == [127, 127, 255]),
      "expected every normal to point up, got {:?}",
      normals.get_pixel(0, 0)
    );
  }

  #[test]
  fn a_slope_leans_against_its_own_rise() {
    // Height climbs with x, so `du` is positive and the normal's x, `-du`, is below the middle.
    let normals: RgbaImage = BumpNormalMap::derive(&plane(8, 1, |x, _| (x * 16) as u8), 0.05);
    let leaning = normals.get_pixel(4, 0).0;

    assert!(leaning[0] < 127, "expected a leftward lean, got {leaning:?}");
    assert_eq!(leaning[1], 127, "expected no lean on an axis that does not slope");
  }

  #[test]
  fn the_kernel_reads_across_the_edge_so_a_tiling_texture_has_no_seam() {
    // The columns on either side of the wrap see the same step, so the seam is not a ridge.
    let normals: RgbaImage = BumpNormalMap::derive(&plane(8, 1, |x, _| (x * 16) as u8), 0.05);

    assert_eq!(
      normals.get_pixel(0, 0).0,
      normals.get_pixel(7, 0).0,
      "the two edges of a wrap see a mirrored step and should answer alike"
    );
  }

  #[test]
  fn a_taller_virtual_height_leans_further() {
    let gentle: RgbaImage = BumpNormalMap::derive(&plane(8, 1, |x, _| (x * 4) as u8), 0.02);
    let steep: RgbaImage = BumpNormalMap::derive(&plane(8, 1, |x, _| (x * 4) as u8), 0.2);

    assert!(
      steep.get_pixel(4, 0).0[0] < gentle.get_pixel(4, 0).0[0],
      "expected the taller height to lean further"
    );
  }
}
