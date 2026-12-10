use std::ops::Range;

use crate::feature::weather::sky::prefilter::sky_prefilter::SkyPrefilter;

/// The parts of a refill of the prefiltered sky cube a frame fills: the first, and how many, of a refill whole, its one
/// part every mip, or of one cut in parts (`PARTS`) where the reflection probe fills the first mip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SkyRefillParts {
  pub first: u32,
  pub count: u32,
  pub is_cut: bool,
}

impl SkyRefillParts {
  /// Parts a refill is cut in where the reflection probe fills the first mip, each as many texels, a mip a quarter of
  /// the one before: the second mip's faces one a part; then the third mip's first four faces; then its last two with
  /// every mip past it. So each mip is whole before a part reads it to blur the next.
  pub(crate) const PARTS: u32 = SkyPrefilter::FACES + 2;
  /// The third mip's faces its first part of the two past the second mip's fills.
  const THIRD_FIRST_FACES: u32 = 4;

  /// The faces of mip `level` they fill: of a refill cut in parts, the first mip none (the probe's) and the rest in the
  /// parts' order; of a refill whole, every mip's.
  pub(crate) fn get_faces(self, level: usize) -> Range<u32> {
    if !self.is_cut {
      return 0..SkyPrefilter::FACES;
    }

    let first: u32 = self.first;
    let last: u32 = (first + self.count).min(Self::PARTS);

    match level {
      0 => 0..0,
      1 => first.min(SkyPrefilter::FACES)..last.min(SkyPrefilter::FACES),
      2 => Self::get_third_faces(first)..Self::get_third_faces(last),
      _ if first < Self::PARTS && last == Self::PARTS => 0..SkyPrefilter::FACES,
      _ => 0..0,
    }
  }

  /// The third mip's faces filled before part `part`.
  fn get_third_faces(part: u32) -> u32 {
    match part.saturating_sub(SkyPrefilter::FACES) {
      0 => 0,
      1 => Self::THIRD_FIRST_FACES,
      _ => SkyPrefilter::FACES,
    }
  }
}
