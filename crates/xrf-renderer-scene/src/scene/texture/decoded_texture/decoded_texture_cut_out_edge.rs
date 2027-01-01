use xrf_image::RgbaImage;

use crate::scene::texture::decoded_texture::DecodedTexture;

/// Taps on each side of a texel, which hold all but a thousandth of the smoothing Gaussian.
const EDGE_RADIUS: usize = 2;

/// Taps read along a row or a column.
const EDGE_TAPS: usize = 2 * EDGE_RADIUS + 1;

impl DecodedTexture {
  /// Greatest distance of a one-bit alpha from 0 or 255, as compressors leave it.
  const ONE_BIT_TOLERANCE: u8 = 8;

  /// Standard deviation in texels of the Gaussian that smooths a one-bit mask before its outline is taken.
  ///
  /// It removes the texel grid's steps while the covered area stays within a thirtieth (3% less on vanilla's grass
  /// atlas, 0.4% on its reeds). A value of 1.0 rounds off leaf teeth, and 0.6 leaves steps visible.
  const EDGE_SMOOTHING: f32 = 0.85;

  /// Returns whether every texel of a level is fully cut or solid, as BC1's cut-out mode stores alpha.
  pub(super) fn is_one_bit(image: &RgbaImage) -> bool {
    image
      .pixels()
      .all(|texel| texel.0[3] <= Self::ONE_BIT_TOLERANCE || texel.0[3] >= u8::MAX - Self::ONE_BIT_TOLERANCE)
  }

  /// Replaces a one-bit level's alpha with a smooth outline, so a magnified edge no longer shows the texel grid.
  ///
  /// The mask is smoothed (`EDGE_SMOOTHING`), and each texel's alpha becomes a half plus its distance in texels to the
  /// smoothed mask's half-way contour, the mask's value over its slope. The alpha still ramps from cut to solid over
  /// one texel, so the surface's alpha reference keeps its meaning.
  ///
  /// No texel changes side: a solid one in a blade one texel thin keeps full alpha, and a cut one in a gap one texel
  /// thin stays cut. Based on Valve's distance-field alpha test (Green, 2007), computed from the one-bit mask itself.
  pub(super) fn smooth_cut_out_edge(image: &mut RgbaImage) {
    let (width, height): (usize, usize) = (image.width() as usize, image.height() as usize);
    let texels: &mut [[u8; 4]] = image.as_chunks_mut::<4>().0;
    let smoothing: [f32; EDGE_TAPS] = Self::get_edge_smoothing_taps();
    let slope: [f32; EDGE_TAPS] = Self::get_edge_slope_taps(&smoothing);
    let clamped = |at: usize, size: usize| at.saturating_sub(EDGE_RADIUS).min(size - 1);
    // Filters a row of the shipped alpha and its slope. The rows it reads are below the last one written, so the
    // rewrite in place needs no copy of the mask.
    let filter_row = |texels: &[[u8; 4]], row: usize, filtered: &mut [[f32; 2]]| {
      let texels: &[[u8; 4]] = &texels[row * width..][..width];

      for (column, sum) in filtered.iter_mut().enumerate() {
        *sum = (0..EDGE_TAPS).fold([0.0; 2], |sum, tap| {
          let value: f32 = f32::from(u8::from(Self::is_solid(texels[clamped(column + tap, width)][3])));

          [sum[0] + smoothing[tap] * value, sum[1] + slope[tap] * value]
        });
      }
    };
    // Ring of filtered rows: while row `r` is written, row `n` from `r - EDGE_RADIUS` to `r + EDGE_RADIUS` is at
    // `n % EDGE_TAPS`.
    let mut window: [Vec<[f32; 2]>; EDGE_TAPS] = std::array::from_fn(|_| vec![[0.0; 2]; width]);

    for (tap, filtered) in window.iter_mut().enumerate() {
      filter_row(texels, clamped(tap, height), filtered);
    }

    for row in 0..height {
      for column in 0..width {
        let [value, across, down]: [f32; 3] = (0..EDGE_TAPS).fold([0.0; 3], |sum, tap| {
          let [smoothed, sloped]: [f32; 2] = window[(row + tap) % EDGE_TAPS][column];

          [
            sum[0] + smoothing[tap] * smoothed,
            sum[1] + smoothing[tap] * sloped,
            sum[2] + slope[tap] * smoothed,
          ]
        });
        let distance: f32 = (value - 0.5) / across.hypot(down).max(1e-3);
        let alpha: &mut u8 = &mut texels[row * width + column][3];

        *alpha = match (Self::is_solid(*alpha), distance < 0.0) {
          (true, true) => u8::MAX,
          (false, false) => 0,
          _ => ((0.5 + distance).clamp(0.0, 1.0) * 255.0).round() as u8,
        };
      }

      if row + 1 < height {
        filter_row(texels, clamped(row + EDGE_TAPS, height), &mut window[row % EDGE_TAPS]);
      }
    }
  }

  /// Returns whether a one-bit alpha is solid.
  fn is_solid(alpha: u8) -> bool {
    alpha >= 128
  }

  /// Returns the smoothing taps, from `-EDGE_RADIUS` to `EDGE_RADIUS` texels, with a sum of one.
  fn get_edge_smoothing_taps() -> [f32; EDGE_TAPS] {
    let taps: [f32; EDGE_TAPS] = std::array::from_fn(|tap| {
      let offset: f32 = tap as f32 - EDGE_RADIUS as f32;

      (-0.5 * (offset / Self::EDGE_SMOOTHING).powi(2)).exp()
    });
    let sum: f32 = taps.iter().sum();

    taps.map(|tap| tap / sum)
  }

  /// Returns the slope taps, the smoothing's derivative scaled so a mask rising by one a texel has a slope of one.
  fn get_edge_slope_taps(smoothing: &[f32; EDGE_TAPS]) -> [f32; EDGE_TAPS] {
    let offset = |tap: usize| tap as f32 - EDGE_RADIUS as f32;
    let scale: f32 = (0..EDGE_TAPS).map(|tap| offset(tap).powi(2) * smoothing[tap]).sum();

    std::array::from_fn(|tap| offset(tap) * smoothing[tap] / scale)
  }
}
