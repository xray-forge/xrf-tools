//! A height field integrated from a tiling normal map (Frankot and Chellappa, "A method for enforcing integrability in
//! shape from shading algorithms", 1988): the normals' slopes projected onto the nearest integrable surface in the
//! Fourier domain, which a tiling texture's wrap makes exact. Where a texture brings no height of its own, its bump is
//! the only account of its relief there is.

use std::f32::consts::TAU;

use xrf_job::parallel::prelude::*;
use xrf_math::simd::prelude::*;
use xrf_math::simd::{Level, dispatch, f32x8};

use crate::scene::texture::fourier_direction::FourierDirection;

/// The least a normal may face out of its surface before its slope is held, so a texel lying flat along it cannot make
/// the slope run away.
const LEAST_FACING: f32 = 0.2;
/// The share of the heights left out at each end when they are scaled into the texture's range, so a lone pit or spike
/// does not flatten the rest.
const OUTLIER_SHARE: f32 = 0.01;

/// Lines of a texture transformed together, a lane of a vector each: enough to fill a register or two, and few enough
/// that reading as many rows of a wide texture at once, which a cache keeps in the same few places, does not evict
/// them.
const LANES: usize = 8;

/// Heights integrated from a tiling normal map, and scaled to the unit range.
///
/// Every pass splits by rows across the pool its caller runs on, each value worked out as on one thread. A terrain's
/// heights are the longest textures a level loads and the last it waits for, so once the other loads are done the idle
/// workers share them.
pub struct HeightField;

impl HeightField {
  /// Texels a wave of relief spans at least before it is faded out of a bump's heights: the grain a normal map shades a
  /// texel at a time raises, under parallax, a fur of thin columns at a glance along the ground.
  pub const BUMP_GRAIN_TEXELS: f32 = 16.0;

  /// Waves across the texture below which relief is faded out of a bump's heights: a normal map's slight bias over its
  /// width, which no eye reads in its shading, integrates to swells across the whole tile that parallax would raise.
  pub const BUMP_LOW_CUT: f32 = 8.0;

  /// The heights under a tiling normal map `width` by `height` texels, both powers of two, each normal in tangent space
  /// (`x` along the texture's width, `y` along its height, `z` out of it): in texels, their mean at nought, relief of
  /// fewer than about `low_cut` waves across the texture and of more than about `high_cut` faded out (neither at
  /// nought). A normal map's `y` may run either way down the texture; the one whose slopes are integrable is taken.
  pub fn integrate_normals(
    width: usize,
    height: usize,
    normals: &[[f32; 3]],
    (low_cut, high_cut): (f32, f32),
  ) -> Vec<f32> {
    let slopes: Vec<(f32, f32)> = normals
      .par_iter()
      .map(|&[x, y, z]| {
        let facing: f32 = z.max(LEAST_FACING);

        (-x / facing, -y / facing)
      })
      .collect();
    let sign: f32 = if Self::get_curl(width, height, &slopes, 1.0) <= Self::get_curl(width, height, &slopes, -1.0) {
      1.0
    } else {
      -1.0
    };
    // Both slopes are real, so one transform carries the two: across as its real part, down as its imaginary one.
    let (mut real, mut imaginary): (Vec<f32>, Vec<f32>) = slopes.par_iter().map(|it| (it.0, it.1 * sign)).unzip();

    Self::transform_2d(width, height, (&mut real, &mut imaginary), FourierDirection::Forward);

    let (mut real, mut imaginary): (Vec<f32>, Vec<f32>) =
      Self::project_slopes(width, height, (&real, &imaginary), (low_cut, high_cut));

    Self::transform_2d(width, height, (&mut real, &mut imaginary), FourierDirection::Inverse);

    real
  }

  /// The transform of the nearest surface's heights, from that of both slopes, across as its real part and down as its
  /// imaginary one, relief faded as [`Self::integrate_normals`] has it.
  ///
  /// A real map's wave and the one running the other way are each other's conjugates. So the two values at such a pair
  /// tell the slopes apart, and one calculation gives the heights at both: each is worked out from the pair's first
  /// index, so both get the same bits.
  fn project_slopes(
    width: usize,
    height: usize,
    (real, imaginary): (&[f32], &[f32]),
    cuts: (f32, f32),
  ) -> (Vec<f32>, Vec<f32>) {
    // The forward difference's own frequency response, so the heights' differences give back the slopes exactly.
    let across: Vec<(f32, f32)> = (0..width).map(|column| Self::difference(column, width)).collect();
    let down: Vec<(f32, f32)> = (0..height).map(|row| Self::difference(row, height)).collect();
    let mut projected: (Vec<f32>, Vec<f32>) = (vec![0.0; real.len()], vec![0.0; imaginary.len()]);

    projected
      .0
      .par_chunks_mut(width)
      .zip(projected.1.par_chunks_mut(width))
      .enumerate()
      .for_each(|(row, (projected_real, projected_imaginary))| {
        let opposite_row: usize = (height - row) % height;

        for column in 0..width {
          let (index, opposite): (usize, usize) =
            (row * width + column, opposite_row * width + (width - column) % width);
          let first: usize = index.min(opposite);
          let (first_row, first_column): (usize, usize) = (first / width, first % width);
          let (height_real, height_imaginary): (f32, f32) = Self::project_wave(
            (first_column, first_row),
            (width, height),
            (across[first_column], down[first_row]),
            (
              real[first],
              imaginary[first],
              real[index.max(opposite)],
              imaginary[index.max(opposite)],
            ),
            cuts,
          );

          projected_real[column] = height_real;
          projected_imaginary[column] = if index <= opposite {
            height_imaginary
          } else {
            -height_imaginary
          };
        }
      });

    projected
  }

  /// The heights' transform at the wave `column`, `row` of a `width` by `height` texture, from the difference's
  /// response there (`across`, `down`) and the slopes' transform at it and at its opposite wave (`real`, `imaginary`,
  /// `opposite_real`, `opposite_imaginary`): nought for the mean, which slopes say nothing of.
  fn project_wave(
    (column, row): (usize, usize),
    (width, height): (usize, usize),
    ((across_x, along_x), (across_y, along_y)): ((f32, f32), (f32, f32)),
    (real, imaginary, opposite_real, opposite_imaginary): (f32, f32, f32, f32),
    (low_cut, high_cut): (f32, f32),
  ) -> (f32, f32) {
    let weight: f32 = across_x * across_x + along_x * along_x + across_y * across_y + along_y * along_y;

    if weight <= f32::EPSILON {
      return (0.0, 0.0);
    }

    let px: f32 = f32::midpoint(real, opposite_real);
    let py: f32 = (imaginary - opposite_imaginary) * 0.5;
    let qx: f32 = f32::midpoint(imaginary, opposite_imaginary);
    let qy: f32 = (opposite_real - real) * 0.5;
    // conj(d_x) P + conj(d_y) Q over |d_x|² + |d_y|², the broadest and the finest waves faded by Gaussian passes.
    let waves: f32 = Self::get_waves(column, width).hypot(Self::get_waves(row, height));
    let broad: f32 = if low_cut > 0.0 {
      1.0 - (-(waves / low_cut).powi(2)).exp()
    } else {
      1.0
    };
    let fine: f32 = if high_cut > 0.0 {
      (-(waves / high_cut).powi(2)).exp()
    } else {
      1.0
    };
    let kept: f32 = broad * fine;

    (
      (across_x * px + along_x * py + across_y * qx + along_y * qy) / weight * kept,
      (across_x * py - along_x * px + across_y * qy - along_y * qx) / weight * kept,
    )
  }

  /// Heights scaled into nought to one about a half: the mean at a half, the larger of the farthest above and below it,
  /// short of `OUTLIER_SHARE` at each end, reaching nought or one.
  pub(crate) fn normalize_heights(heights: &[f32]) -> Vec<f32> {
    let mean: f32 = heights.iter().sum::<f32>() / heights.len().max(1) as f32;
    // Every sixteenth height is enough to find where the ends lie.
    let mut sampled: Vec<f32> = heights.iter().step_by(16).map(|it| it - mean).collect();

    sampled.sort_by(f32::total_cmp);

    let last: usize = sampled.len().saturating_sub(1);
    let low: f32 = sampled
      .get((last as f32 * OUTLIER_SHARE) as usize)
      .copied()
      .unwrap_or(0.0);
    let high: f32 = sampled
      .get((last as f32 * (1.0 - OUTLIER_SHARE)) as usize)
      .copied()
      .unwrap_or(0.0);
    let reach: f32 = (-low).max(high).max(1e-6);

    heights
      .par_iter()
      .map(|it| (0.5 + (it - mean) * 0.5 / reach).clamp(0.0, 1.0))
      .collect()
  }

  /// How far slopes `x` and `y`, `y` taken with `sign`, are from any surface's: the sum of their curl's squares over
  /// the wrapped texture, a row at a time.
  fn get_curl(width: usize, height: usize, slopes: &[(f32, f32)], sign: f32) -> f32 {
    let line = |row: usize| &slopes[(row % height) * width..][..width];
    let rows: Vec<f32> = (0..height)
      .into_par_iter()
      .map(|row| {
        let (above, here, below) = (line(row + height - 1), line(row), line(row + 1));

        (0..width)
          .map(|column| {
            let (before, after): (usize, usize) = ((column + width - 1) % width, (column + 1) % width);
            let down: f32 = below[column].0 - above[column].0;
            let across: f32 = (here[after].1 - here[before].1) * sign;

            (down - across) * (down - across)
          })
          .sum()
      })
      .collect();

    rows.iter().sum()
  }

  /// Waves across the texture frequency `index` of `size` stands for, either way.
  fn get_waves(index: usize, size: usize) -> f32 {
    index.min(size - index) as f32
  }

  /// The forward difference's response at frequency `index` of `size`: `e^(iω) - 1`, as its real and imaginary parts.
  fn difference(index: usize, size: usize) -> (f32, f32) {
    let turn: f32 = TAU * index as f32 / size as f32;

    (turn.cos() - 1.0, turn.sin())
  }

  /// A two dimensional discrete Fourier transform in place, `width` by `height`, both powers of two: rows, then
  /// columns as the rows of its transpose; the inverse scaled by the texel count.
  fn transform_2d(
    width: usize,
    height: usize,
    (real, imaginary): (&mut [f32], &mut [f32]),
    direction: FourierDirection,
  ) {
    let mut columns: (Vec<f32>, Vec<f32>) = (vec![0.0; real.len()], vec![0.0; imaginary.len()]);

    Self::transform_rows(width, (real, imaginary), &Self::create_twiddles(width, direction));
    Self::transpose(width, height, (real, imaginary), (&mut columns.0, &mut columns.1));
    Self::transform_rows(
      height,
      (&mut columns.0, &mut columns.1),
      &Self::create_twiddles(height, direction),
    );
    Self::transpose(height, width, (&columns.0, &columns.1), (real, imaginary));

    if direction == FourierDirection::Inverse {
      let scale: f32 = 1.0 / (width * height) as f32;

      real.par_iter_mut().for_each(|it| *it *= scale);
      imaginary.par_iter_mut().for_each(|it| *it *= scale);
    }
  }

  /// Transforms every row of `width` values, `LANES` rows at a time.
  fn transform_rows(width: usize, (real, imaginary): (&mut [f32], &mut [f32]), twiddles: &[(f32, f32)]) {
    real
      .par_chunks_mut(width * LANES)
      .zip(imaginary.par_chunks_mut(width * LANES))
      .for_each(|(real, imaginary)| {
        let rows: usize = real.len() / width;

        Self::transform_lines((real, imaginary), twiddles, rows, |index, lane| lane * width + index);
      });
  }

  /// Writes `height` rows of `width` values into `transposed` as `width` rows of `height`, `LANES` of them at a time.
  fn transpose(
    width: usize,
    height: usize,
    (real, imaginary): (&[f32], &[f32]),
    (transposed_real, transposed_imaginary): (&mut [f32], &mut [f32]),
  ) {
    transposed_real
      .par_chunks_mut(height * LANES)
      .zip(transposed_imaginary.par_chunks_mut(height * LANES))
      .enumerate()
      .for_each(|(chunk, (transposed_real, transposed_imaginary))| {
        let (first, columns): (usize, usize) = (chunk * LANES, transposed_real.len() / height);

        for row in 0..height {
          for lane in 0..columns {
            let (from, to): (usize, usize) = (row * width + first + lane, lane * height + row);

            transposed_real[to] = real[from];
            transposed_imaginary[to] = imaginary[from];
          }
        }
      });
  }

  /// Transforms up to `LANES` lines of a texture together, each value of a line where `at` finds it by its index and
  /// its line: copied side by side, so one step of the transform is the same arithmetic over a whole row of them.
  fn transform_lines(
    (real, imaginary): (&mut [f32], &mut [f32]),
    twiddles: &[(f32, f32)],
    lines: usize,
    at: impl Fn(usize, usize) -> usize,
  ) {
    let mut side: Vec<([f32; LANES], [f32; LANES])> = vec![([0.0; LANES], [0.0; LANES]); twiddles.len() * 2];

    for (index, (reals, imaginaries)) in side.iter_mut().enumerate() {
      for lane in 0..lines {
        reals[lane] = real[at(index, lane)];
        imaginaries[lane] = imaginary[at(index, lane)];
      }
    }

    dispatch!(Level::new(), simd => Self::transform(simd, &mut side, twiddles));

    for (index, (reals, imaginaries)) in side.iter().enumerate() {
      for lane in 0..lines {
        real[at(index, lane)] = reals[lane];
        imaginary[at(index, lane)] = imaginaries[lane];
      }
    }
  }

  /// The turns a transform of `size` multiplies by, `e^(∓2πik/size)` for the first half of `k`, as cosine and sine.
  fn create_twiddles(size: usize, direction: FourierDirection) -> Vec<(f32, f32)> {
    let direction: f32 = match direction {
      FourierDirection::Forward => -1.0,
      FourierDirection::Inverse => 1.0,
    };

    (0..size / 2)
      .map(|index| {
        let (sine, cosine): (f32, f32) = (direction * TAU * index as f32 / size as f32).sin_cos();

        (cosine, sine)
      })
      .collect()
  }

  /// A one dimensional radix-2 Cooley-Tukey transform in place, unscaled, of `LANES` lines side by side, by the
  /// `twiddles` of their length, a power of two.
  ///
  /// - What: the eight lines are a lane each, so one step of the transform is done for all of them at once.
  /// - Why: the four passes over a texture are most of what its heights cost. Beside each other the lines need no
  ///   shuffling, where a vector along one line would. Arrays of eight are left one value at a time where a program is
  ///   linked for size, as ours are.
  /// - Gain: the heights of a 2048² bump take 0.6 of the time on an M3 Pro, with the same bits.
  #[inline(always)]
  fn transform<S: Simd>(simd: S, values: &mut [([f32; LANES], [f32; LANES])], twiddles: &[(f32, f32)]) {
    let size: usize = values.len();
    let bits: u32 = size.trailing_zeros();

    for index in 0..size {
      let reversed: usize = index.reverse_bits() >> (usize::BITS - bits);

      if reversed > index {
        values.swap(index, reversed);
      }
    }

    let mut span: usize = 2;

    while span <= size {
      let half: usize = span / 2;

      for block in values.chunks_exact_mut(span) {
        let (evens, odds) = block.split_at_mut(half);
        let turns = twiddles.iter().step_by(size / span);

        for (((even_real, even_imaginary), (odd_real, odd_imaginary)), &(cosine, sine)) in
          evens.iter_mut().zip(odds).zip(turns)
        {
          let [cosine, sine]: [f32x8<S>; 2] = [cosine, sine].map(|turn| f32x8::splat(simd, turn));
          let [even_reals, even_imaginaries, odd_reals, odd_imaginaries]: [f32x8<S>; 4] =
            [&*even_real, &*even_imaginary, &*odd_real, &*odd_imaginary].map(|lanes| f32x8::from_slice(simd, lanes));
          let turned_reals: f32x8<S> = odd_reals * cosine - odd_imaginaries * sine;
          let turned_imaginaries: f32x8<S> = odd_reals * sine + odd_imaginaries * cosine;

          (even_reals - turned_reals).store_slice(odd_real);
          (even_imaginaries - turned_imaginaries).store_slice(odd_imaginary);
          (even_reals + turned_reals).store_slice(even_real);
          (even_imaginaries + turned_imaginaries).store_slice(even_imaginary);
        }
      }

      span *= 2;
    }
  }
}
