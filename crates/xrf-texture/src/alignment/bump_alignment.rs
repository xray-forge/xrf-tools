use image::imageops::{self, FilterType};
use image::{ImageBuffer, Luma};
use serde::Serialize;
use xrf_dds::RgbaImage;
use xrf_math::simd::prelude::*;
use xrf_math::simd::{Level, dispatch, f32x8};

use crate::alignment::bump_correlation_sums::BumpCorrelationSums;
use crate::alignment::{BumpAlignmentLevel, BumpAlignmentVerdict};

/// One value per texel: stored in `f32`, correlated in `f64`.
type Field = ImageBuffer<Luma<f32>, Vec<f32>>;

/// Comparison of a bump's edges with its diffuse's, against the agreement they would have by chance.
///
/// A set authored together has its cracks, seams and atlas outlines at the same texels in both. Textures from different
/// sets agree no more than the bump does when shifted along the tile. Edges are compared rather than slopes, because an
/// atlas's bump often lies flat along the outlines where its diffuse changes most.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BumpAlignment {
  /// Size in texels of the diffuse's base level.
  pub diffuse_size: [u32; 2],
  /// Size in texels of the bump's base level.
  pub bump_size: [u32; 2],
  /// Correlation of the diffuse's edges with the bump's, or `None` where either has nothing to compare.
  pub correlation: Option<f64>,
  /// Highest correlation with the bump shifted along the tile, which the two share by chance.
  pub chance: Option<f64>,
  /// Correlation above chance, which the verdict judges.
  pub lift: Option<f64>,
  pub verdict: BumpAlignmentVerdict,
}

impl BumpAlignment {
  /// Longest side in texels of the compared levels.
  ///
  /// At 256 a bump's fine relief averages away, and 96 aligned sets of the stock extended tree read as mismatched.
  pub const MEASURED_SIDE: u32 = 512;
  /// Number of shifts along the tile that measure chance.
  ///
  /// They are the first points of Roberts' R2 sequence: evenly spread and never a whole fraction of the tile, so a
  /// repeating pattern does not line up with itself.
  pub const CHANCE_SHIFTS: u32 = 8;
  /// Spread below which a field's values carry nothing to compare.
  const FEATURELESS_SPREAD: f64 = 1e-3;
  /// Correlations in one comparison: the unshifted tile and each shift that measures chance.
  pub(super) const SHIFTS: usize = Self::CHANCE_SHIFTS as usize + 1;
  /// Texels whose gradients are measured at once.
  const LANES: usize = 8;

  /// Compares a diffuse with its bump.
  ///
  /// Each file can be released once [`BumpAlignmentLevel::read`] has read it, before this slower step.
  pub fn compare(diffuse: &BumpAlignmentLevel, bump: &BumpAlignmentLevel) -> Self {
    Self::measure(diffuse.base_size, &diffuse.image, bump.base_size, &bump.image)
  }

  /// Compares decoded levels of a diffuse and a bump whose base levels are `diffuse_size` and `bump_size`.
  ///
  /// Both are sampled over the same texture coordinates, at the smaller of the two sizes along each side.
  pub fn measure(diffuse_size: [u32; 2], diffuse: &RgbaImage, bump_size: [u32; 2], bump: &RgbaImage) -> Self {
    let (width, height): (u32, u32) = (diffuse.width().min(bump.width()), diffuse.height().min(bump.height()));
    let featureless = || Self {
      diffuse_size,
      bump_size,
      correlation: None,
      chance: None,
      lift: None,
      verdict: BumpAlignmentVerdict::Featureless,
    };

    // Too few texels for a shift to move an edge.
    if width < 4 || height < 4 {
      return featureless();
    }

    let edges: Field = Self::colour_edges(diffuse, width, height);
    let relief: Field = Self::normal_edges(bump, width, height);
    let mut shifts: [(u32, u32); Self::SHIFTS] = [(0, 0); Self::SHIFTS];

    // The unshifted tile is first, then the shifts that measure chance.
    for (index, shift) in (1..=Self::CHANCE_SHIFTS).zip(&mut shifts[1..]) {
      // R2's generator: the inverse of the plastic number and its square.
      let (across, down): (f64, f64) = (
        (f64::from(index) * 0.754_877_666).fract(),
        (f64::from(index) * 0.569_840_291).fract(),
      );

      *shift = (
        ((f64::from(width) * across) as u32).max(1),
        ((f64::from(height) * down) as u32).max(1),
      );
    }

    let [aligned, shifted @ ..] = Self::correlations(&edges, &relief, shifts);
    let Some(correlation) = aligned else {
      return featureless();
    };
    let chance: f64 = shifted.into_iter().flatten().fold(f64::MIN, f64::max);
    let lift: f64 = correlation - chance;

    Self {
      diffuse_size,
      bump_size,
      correlation: Some(correlation),
      chance: Some(chance),
      lift: Some(lift),
      verdict: BumpAlignmentVerdict::of(lift),
    }
  }

  /// Returns the edges of the diffuse's stored colour, so a change of hue counts as much as one of lightness.
  fn colour_edges(image: &RgbaImage, width: u32, height: u32) -> Field {
    Self::edges_of(image, [0, 1, 2], |value| value / 255.0, width, height)
  }

  /// Returns the edges of the bump's normal, stored with `x` in alpha, `y` in blue and `z` in green; the gloss is
  /// ignored.
  fn normal_edges(image: &RgbaImage, width: u32, height: u32) -> Field {
    Self::edges_of(image, [3, 2, 1], |value| value / 255.0 * 2.0 - 1.0, width, height)
  }

  /// Returns the summed gradient lengths of the `channels` of `image` at `width` by `height`, each byte read through
  /// `value`.
  fn edges_of(image: &RgbaImage, channels: [usize; 3], value: impl Fn(f32) -> f32, width: u32, height: u32) -> Field {
    let mut table: [f32; 256] = [0.0; 256];

    for (byte, entry) in (0..=u8::MAX).zip(&mut table) {
      *entry = value(f32::from(byte));
    }

    let planes: [Field; 3] = channels.map(|channel| {
      let mut plane: Field = Field::new(image.width(), image.height());
      let values: &mut [f32] = &mut plane;

      for (texel, pixel) in values.iter_mut().zip(image.as_raw().as_chunks::<4>().0) {
        *texel = table[usize::from(pixel[channel])];
      }

      if image.dimensions() == (width, height) {
        plane
      } else {
        imageops::resize(&plane, width, height, FilterType::Triangle)
      }
    });

    Self::edges_from(&planes)
  }

  /// Returns the summed Sobel gradient lengths of three channels of equal size, wrapping at the tile's edges.
  fn edges_from(planes: &[Field; 3]) -> Field {
    let (width, height): (u32, u32) = planes[0].dimensions();
    let (columns, rows): (usize, usize) = (width as usize, height as usize);
    let mut edges: Field = Field::new(width, height);
    let values: &mut [f32] = &mut edges;
    // Whole vectors; results past the row's end are dropped.
    let padded: usize = columns.next_multiple_of(Self::LANES);
    let mut squares: Vec<f32> = vec![0.0; padded];
    // The rows above, at and below, each with one wrapped texel on either side.
    let mut window: [Vec<f32>; 3] = std::array::from_fn(|_| vec![0.0; padded + 2]);

    for (y, row) in values.chunks_exact_mut(columns).enumerate() {
      squares.fill(0.0);

      for plane in planes {
        for (line, source) in window.iter_mut().zip([y + rows - 1, y, y + 1]) {
          let source: &[f32] = &plane.as_raw()[source % rows * columns..][..columns];

          line[0] = source[columns - 1];
          line[1..=columns].copy_from_slice(source);
          line[columns + 1] = source[0];
        }

        dispatch!(Level::new(), simd => Self::add_squared_gradients(simd, &window, &mut squares));
      }

      for (edge, square) in row.iter_mut().zip(&squares) {
        *edge = square.sqrt();
      }
    }

    edges
  }

  /// Adds one channel's gradient length at each texel of a row to `squares`; `window` holds the rows around it.
  ///
  /// The length equals `hypot`, taken in `f64`, whose range no squared `f32` leaves.
  ///
  /// - What: each lane is one of eight neighbouring texels, and reading a row one texel further on shifts every lane to
  ///   its right neighbour. The lengths need `f64`, so each vector is widened into a low and a high half and narrowed
  ///   back.
  /// - Why: it runs for every texel of six channels, and a call to `hypot` for each would allow only one texel at a
  ///   time.
  /// - Gain: with [`BumpCorrelationSums`], a comparison takes 0.6 of the time on an M3 Pro, with the same bits.
  #[inline(always)]
  fn add_squared_gradients<S: Simd>(simd: S, [above, middle, below]: &[Vec<f32>; 3], squares: &mut [f32]) {
    let two: f32x8<S> = f32x8::splat(simd, 2.0);

    for (squares, first) in squares
      .as_chunks_mut::<{ Self::LANES }>()
      .0
      .iter_mut()
      .zip((0..).step_by(Self::LANES))
    {
      // Loads a row of `window` from the texel before, at or after each of these, for an offset of 0, 1 or 2.
      let at = |line: &[f32], offset: usize| f32x8::from_slice(simd, &line[first + offset..][..Self::LANES]);
      let across: f32x8<S> =
        at(above, 2) + two * at(middle, 2) + at(below, 2) - at(above, 0) - two * at(middle, 0) - at(below, 0);
      let down: f32x8<S> =
        at(below, 0) + two * at(below, 1) + at(below, 2) - at(above, 0) - two * at(above, 1) - at(above, 2);
      let (across_low, across_high) = simd.widen_f32x8(across);
      let (down_low, down_high) = simd.widen_f32x8(down);
      let lengths: f32x8<S> = simd.narrow_f64x4(
        (across_low * across_low + down_low * down_low).sqrt(),
        (across_high * across_high + down_high * down_high).sqrt(),
      );

      (f32x8::from_slice(simd, squares) + lengths * lengths).store_slice(squares);
    }
  }

  /// Returns Pearson's correlation of two fields of equal size, with the second shifted by each of `shifts` along the
  /// tile.
  ///
  /// A result is `None` where either field is nearly constant. One pass serves every shift, and each result equals
  /// correlating at that shift alone.
  fn correlations(first: &Field, second: &Field, shifts: [(u32, u32); Self::SHIFTS]) -> [Option<f64>; Self::SHIFTS] {
    let (width, height): (u32, u32) = first.dimensions();
    let count: f64 = f64::from(width) * f64::from(height);
    let mean = |field: &Field| field.pixels().map(|it| f64::from(it[0])).sum::<f64>() / count;
    let mut sums: BumpCorrelationSums = BumpCorrelationSums::new(mean(first), mean(second));
    let (columns, rows): (usize, usize) = (width as usize, height as usize);
    let offsets: [(usize, usize); Self::SHIFTS] =
      shifts.map(|(across, down)| ((across % width) as usize, (down % height) as usize));
    let second_values: &[f32] = second.as_raw();
    // The second field's texel at each shift, for each texel of the first field's row.
    let mut shifted_row: Vec<[f32; Self::SHIFTS]> = vec![[0.0; Self::SHIFTS]; columns];

    for (y, first_row) in first.as_raw().chunks_exact(columns).enumerate() {
      for (shift, (across, down)) in offsets.iter().enumerate() {
        let (start, end): (&[f32], &[f32]) = second_values[(y + down) % rows * columns..][..columns].split_at(*across);

        for (texel, value) in shifted_row.iter_mut().zip(end.iter().chain(start)) {
          texel[shift] = *value;
        }
      }

      sums.add_row(first_row, &shifted_row);
    }

    let spread: f64 = Self::FEATURELESS_SPREAD.powi(2) * count;

    std::array::from_fn(|shift| sums.get_correlation(shift, spread))
  }
}
