use crate::details::level_detail_atlas::LevelDetailAtlas;

/// Pixels of a cell along one side of its atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LevelDetailCellSpan {
  pub(crate) start: u32,
  pub(crate) length: u32,
}

impl LevelDetailCellSpan {
  /// Shortest span, the side of a DXT block, so a cut texture encodes the atlas's blocks again.
  const SHORTEST: u32 = 4;

  /// Largest part of the side that coordinates may reach past it and still draw from its edge. A model often reaches a
  /// little outside its texture; one that repeats the atlas reaches further.
  const OVERSHOOT: f32 = 1.0 / 256.0;

  /// Returns the smallest span of a power of two pixels at a multiple of its length that holds `coordinates`, fractions
  /// of `size`, or `None` without any.
  ///
  /// Coordinates past the atlas by more than [`Self::OVERSHOOT`] give its whole side.
  pub(crate) fn around(coordinates: impl Iterator<Item = f32>, size: u32) -> Option<Self> {
    let (low, high) = coordinates.fold((f32::MAX, f32::MIN), |(low, high), coordinate| {
      (low.min(coordinate), high.max(coordinate))
    });

    if low > high {
      return None;
    }

    let first: f32 = (low * size as f32 + LevelDetailAtlas::PIXEL_TOLERANCE).floor();
    let last: f32 = (high * size as f32 - LevelDetailAtlas::PIXEL_TOLERANCE)
      .ceil()
      .max(first + 1.0)
      - 1.0;
    let whole: Self = Self { start: 0, length: size };

    let edge: f32 = size as f32 - 1.0;
    let overshoot: f32 = size as f32 * Self::OVERSHOOT;

    if first < -overshoot || last > edge + overshoot {
      return Some(whole);
    }

    let (first, last) = (first.clamp(0.0, edge) as u32, last.clamp(0.0, edge) as u32);
    let mut length: u32 = Self::SHORTEST;

    while length < size && first / length != last / length {
      length *= 2;
    }

    let start: u32 = first / length * length;

    Some(if start + length <= size {
      Self { start, length }
    } else {
      whole
    })
  }

  pub(crate) fn holds(&self, other: &Self) -> bool {
    self.start <= other.start && other.get_end() <= self.get_end()
  }

  pub(crate) fn overlaps(&self, other: &Self) -> bool {
    self.start < other.get_end() && other.start < self.get_end()
  }

  /// Returns the span over both.
  pub(crate) fn join(&self, other: &Self) -> Self {
    let start: u32 = self.start.min(other.start);

    Self {
      start,
      length: self.get_end().max(other.get_end()) - start,
    }
  }

  fn get_end(&self) -> u32 {
    self.start + self.length
  }
}
