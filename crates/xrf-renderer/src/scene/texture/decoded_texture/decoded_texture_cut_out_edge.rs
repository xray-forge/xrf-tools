use xrf_dds::RgbaImage;

use crate::scene::texture::decoded_texture::DecodedTexture;

/// The taps either side of a texel the edge's smoothing reads, which hold all but a thousandth of its Gaussian.
const EDGE_RADIUS: usize = 2;

/// The taps the edge's smoothing reads across a row or down a column.
const EDGE_TAPS: usize = 2 * EDGE_RADIUS + 1;

impl DecodedTexture {
  /// How far a one-bit alpha may stray from nought or full, as a compressor leaves it: within a thirty-second.
  const ONE_BIT_TOLERANCE: u8 = 8;

  /// The Gaussian a one-bit mask is smoothed by before its outline is taken, in texels: the outline loses the texel
  /// grid's steps and the texture keeps what its reference cuts within a thirtieth (vanilla's grass atlas 3% less, its
  /// reeds 0.4%); 1.0 rounds a leaf's teeth off, 0.6 leaves steps showing.
  const EDGE_SMOOTHING: f32 = 0.85;

  /// Whether a level's alpha is one bit, every texel cut or solid, as BC1's cut-out mode stores it.
  pub(super) fn is_one_bit(image: &RgbaImage) -> bool {
    image
      .pixels()
      .all(|texel| texel.0[3] <= Self::ONE_BIT_TOLERANCE || texel.0[3] >= u8::MAX - Self::ONE_BIT_TOLERANCE)
  }

  /// Rewrites a one-bit level's alpha as the coverage a bilinear filter reads across a smooth outline in place of the
  /// texel grid's steps: its mask smoothed (`EDGE_SMOOTHING`), and each texel half-way plus its distance in texels to
  /// the smoothed mask's half-way contour, the mask's value there over its slope. So the alpha still ramps from cut to
  /// solid across one texel, as the shipped alpha read bilinearly does, and a surface's reference and the cut's lift
  /// with distance keep their meaning, while the outline the cut follows runs between the texels, a straight edge
  /// staying where its texels put it and a stepped one becoming the line or curve it steps along: a magnified blade no
  /// longer shows the texel grid, a minified one no longer snaps to it. No texel changes side: a solid one the
  /// smoothing would cut, in a blade a texel thin, keeps its full alpha, and a cut one it would fill, in a gap a texel
  /// thin, stays cut. Valve's distance-field alpha test (Green, 2007), made from the one-bit mask itself.
  pub(super) fn smooth_cut_out_edge(image: &mut RgbaImage) {
    let (width, height): (usize, usize) = (image.width() as usize, image.height() as usize);
    let texels: &mut [[u8; 4]] = image.as_chunks_mut::<4>().0;
    let smoothing: [f32; EDGE_TAPS] = Self::get_edge_smoothing_taps();
    let slope: [f32; EDGE_TAPS] = Self::get_edge_slope_taps(&smoothing);
    let clamped = |at: usize, size: usize| at.saturating_sub(EDGE_RADIUS).min(size - 1);
    // A row filtered across, smoothed and sloped, read off its shipped alpha: every row it reads lies below the last
    // one written, so the rewrite needs no copy of the mask.
    let filter_row = |texels: &[[u8; 4]], row: usize, filtered: &mut [[f32; 2]]| {
      let texels: &[[u8; 4]] = &texels[row * width..][..width];

      for (column, sum) in filtered.iter_mut().enumerate() {
        *sum = (0..EDGE_TAPS).fold([0.0; 2], |sum, tap| {
          let value: f32 = f32::from(u8::from(Self::is_solid(texels[clamped(column + tap, width)][3])));

          [sum[0] + smoothing[tap] * value, sum[1] + slope[tap] * value]
        });
      }
    };
    // The filtered rows about the one written: while row `r` is written, rows `r - EDGE_RADIUS` through
    // `r + EDGE_RADIUS` stand at `r % EDGE_TAPS` onwards, and the row the window leaves takes the one it reaches.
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

  /// Whether a one-bit alpha keeps its texel.
  fn is_solid(alpha: u8) -> bool {
    alpha >= 128
  }

  /// The smoothing's taps, from `-EDGE_RADIUS` to `EDGE_RADIUS` texels, summing to one.
  fn get_edge_smoothing_taps() -> [f32; EDGE_TAPS] {
    let taps: [f32; EDGE_TAPS] = std::array::from_fn(|tap| {
      let offset: f32 = tap as f32 - EDGE_RADIUS as f32;

      (-0.5 * (offset / Self::EDGE_SMOOTHING).powi(2)).exp()
    });
    let sum: f32 = taps.iter().sum();

    taps.map(|tap| tap / sum)
  }

  /// The smoothing's slope taps: its derivative, scaled so a mask rising a unit a texel reads a slope of one.
  fn get_edge_slope_taps(smoothing: &[f32; EDGE_TAPS]) -> [f32; EDGE_TAPS] {
    let offset = |tap: usize| tap as f32 - EDGE_RADIUS as f32;
    let scale: f32 = (0..EDGE_TAPS).map(|tap| offset(tap).powi(2) * smoothing[tap]).sum();

    std::array::from_fn(|tap| offset(tap) * smoothing[tap] / scale)
  }
}
