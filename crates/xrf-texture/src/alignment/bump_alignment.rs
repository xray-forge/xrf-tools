use image::imageops::{self, FilterType};
use image::{ImageBuffer, Luma};
use serde::Serialize;
use xrf_dds::RgbaImage;
use xrf_math::simd::prelude::*;
use xrf_math::simd::{Level, dispatch, f32x8};

use crate::alignment::bump_correlation_sums::BumpCorrelationSums;
use crate::alignment::{BumpAlignmentLevel, BumpAlignmentVerdict};

/// One value a texel, as both textures are compared: `f32` storage for a texture-sized buffer, the correlation taken
/// in `f64`.
type Field = ImageBuffer<Luma<f32>, Vec<f32>>;

/// Whether a bump belongs to its diffuse: how closely the bump's edges follow the diffuse's, against how closely they
/// would by chance.
///
/// A set authored together draws its relief from the picture, so a crack, a seam, a rivet or an atlas island's outline
/// is an edge in both at the same texels. A diffuse from one set over a bump from another shares nothing but what any
/// two textures do, which is what the bump shifted along the tile measures. Edges are compared rather than the bump's
/// slopes: an atlas's bump often lies flat along the outlines where its diffuse changes most.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BumpAlignment {
  /// Texels a side of the diffuse's base level.
  pub diffuse_size: [u32; 2],
  /// Texels a side of the bump's base level.
  pub bump_size: [u32; 2],
  /// The correlation of the diffuse's edges with the bump's, texel for texel; `None` where one carries nothing to
  /// compare.
  pub correlation: Option<f64>,
  /// The highest correlation of the bump shifted along the tile, what the two share by chance.
  pub chance: Option<f64>,
  /// How far the correlation rises over chance, which the verdict judges.
  pub lift: Option<f64>,
  pub verdict: BumpAlignmentVerdict,
}

impl BumpAlignment {
  /// Texels the longer side of the compared levels holds at most: at 256 a bump's fine relief, corrugation or an atlas
  /// island's bevel, averaged away, and 96 of the stock extended tree's sets read as mismatched that read as aligned
  /// here.
  pub const MEASURED_SIDE: u32 = 512;
  /// Shifts along the tile that measure chance, their highest correlation taken: the first points of Roberts' R2
  /// sequence, spread evenly over the tile and never a whole fraction of it, so a pattern repeating a whole number of
  /// times across the tile does not line up with itself.
  pub const CHANCE_SHIFTS: u32 = 8;
  /// The spread a field's values stay under when it carries nothing to compare.
  const FEATURELESS_SPREAD: f64 = 1e-3;
  /// Correlations a comparison takes: the tile as it lies, and each shift measuring chance.
  pub(super) const SHIFTS: usize = Self::CHANCE_SHIFTS as usize + 1;
  /// Texels whose gradients are measured at once.
  const LANES: usize = 8;

  /// Compares a diffuse with its bump, each read at its largest level within [`Self::MEASURED_SIDE`].
  ///
  /// A caller comparing many pairs can let each file go once [`BumpAlignmentLevel::read`] has read it: the comparison
  /// takes most of the time.
  pub fn compare(diffuse: &BumpAlignmentLevel, bump: &BumpAlignmentLevel) -> Self {
    Self::measure(diffuse.base_size, &diffuse.image, bump.base_size, &bump.image)
  }

  /// Compares decoded levels of a diffuse and a bump whose base levels are `diffuse_size` and `bump_size`.
  ///
  /// Both are sampled over the same texture coordinates whatever their proportions, so they are compared at the
  /// coarser of the two along each side, neither read finer than it was drawn.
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

    // A few texels a side hold no edge a shift could move off.
    if width < 4 || height < 4 {
      return featureless();
    }

    let edges: Field = Self::colour_edges(diffuse, width, height);
    let relief: Field = Self::normal_edges(bump, width, height);
    let mut shifts: [(u32, u32); Self::SHIFTS] = [(0, 0); Self::SHIFTS];

    // The tile as it lies first, then the shifts that measure chance.
    for (index, shift) in (1..=Self::CHANCE_SHIFTS).zip(&mut shifts[1..]) {
      // R2's generator, the plastic number's inverse and its square.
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

  /// The diffuse's colour as it is stored, a channel each: an edge is where the picture changes, in hue as much as in
  /// lightness, whatever light it decodes to.
  fn colour_edges(image: &RgbaImage, width: u32, height: u32) -> Field {
    Self::edges_of(image, [0, 1, 2], |value| value / 255.0, width, height)
  }

  /// The bump's normal, a component each: stored reversed behind the gloss, `x` in alpha, `y` in blue and `z` in
  /// green. The gloss is left out, being no part of the relief.
  fn normal_edges(image: &RgbaImage, width: u32, height: u32) -> Field {
    Self::edges_of(image, [3, 2, 1], |value| value / 255.0 * 2.0 - 1.0, width, height)
  }

  /// How sharply the picture in `channels` of `image` changes at each texel at `width` by `height`, each byte read
  /// through `value`: every channel's gradient length together.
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

  /// Three same-sized channels' Sobel gradient lengths together at each texel, wrapping at the tile's edges.
  fn edges_from(planes: &[Field; 3]) -> Field {
    let (width, height): (u32, u32) = planes[0].dimensions();
    let (columns, rows): (usize, usize) = (width as usize, height as usize);
    let mut edges: Field = Field::new(width, height);
    let values: &mut [f32] = &mut edges;
    // Whole vectors, what is past the row's end being measured and dropped.
    let padded: usize = columns.next_multiple_of(Self::LANES);
    let mut squares: Vec<f32> = vec![0.0; padded];
    // The row above, this one and the one below, each with the texel before its first and the one after its last.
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

  /// Adds one channel's squared gradient length at each texel of a row to `squares`, `window` holding the rows about
  /// it.
  ///
  /// The length is taken as `hypot` answers it, in `f64`, whose range no squared `f32` leaves.
  ///
  /// - What: the Sobel sums of eight neighbouring texels are taken at once, a lane each. Reading the row one texel
  ///   further on shifts every lane to its right neighbour. The lengths need `f64`, where a vector holds half as many
  ///   lanes, so each vector is widened into a low and a high half and narrowed back.
  /// - Why: it runs for every texel of six channels, three of each texture, and a call to `hypot` for each would hold
  ///   the loop to one texel at a time.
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
      // A row of `window` from the texel before, at or after each of these, at 0, 1 or 2.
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

  /// Pearson's correlation of two same-sized fields at each of `shifts`, the second read that many texels along the
  /// tile; `None` where either is as good as constant.
  ///
  /// One pass serves every shift, and each answer is exactly what correlating at that shift alone gives.
  fn correlations(first: &Field, second: &Field, shifts: [(u32, u32); Self::SHIFTS]) -> [Option<f64>; Self::SHIFTS] {
    let (width, height): (u32, u32) = first.dimensions();
    let count: f64 = f64::from(width) * f64::from(height);
    let mean = |field: &Field| field.pixels().map(|it| f64::from(it[0])).sum::<f64>() / count;
    let mut sums: BumpCorrelationSums = BumpCorrelationSums::new(mean(first), mean(second));
    let (columns, rows): (usize, usize) = (width as usize, height as usize);
    let offsets: [(usize, usize); Self::SHIFTS] =
      shifts.map(|(across, down)| ((across % width) as usize, (down % height) as usize));
    let second_values: &[f32] = second.as_raw();
    // What each shift reads beside each texel of the first field's row.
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
