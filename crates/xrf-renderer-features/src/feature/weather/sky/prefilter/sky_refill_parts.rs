use std::ops::Range;

use crate::feature::weather::sky::prefilter::sky_prefilter::SkyPrefilter;

/// Parts of a prefiltered sky cube refill that a frame fills: the first part and their count.
///
/// A whole refill has one part, which holds every mip. A refill cut in parts (`PARTS`) runs while the reflection probe
/// fills the first mip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SkyRefillParts {
  pub first: u32,
  pub count: u32,
  pub is_cut: bool,
}

impl SkyRefillParts {
  /// Parts of a refill while the reflection probe fills the first mip.
  ///
  /// The parts take about the same time. The first six fill one face each of the second mip, the next one four faces of
  /// the third mip, as many texels, and the one after it the other two with the fourth mip. The last one fills every
  /// later mip, whose cost is their passes rather than their few texels. So each mip is whole before the next is
  /// blurred from it.
  pub(crate) const PARTS: u32 = SkyPrefilter::FACES + 3;
  /// Faces of the third mip filled by the first part after the second mip.
  const THIRD_FIRST_FACES: u32 = 4;
  /// Part that completes the third mip and fills the fourth.
  const FOURTH_PART: u32 = SkyPrefilter::FACES + 1;

  /// Returns the faces of mip `level` that the parts fill.
  ///
  /// A whole refill fills every face. A refill in parts fills none of the first mip, which the probe draws.
  pub(crate) fn get_faces(self, level: usize) -> Range<u32> {
    if !self.is_cut {
      return 0..SkyPrefilter::FACES;
    }

    let first: u32 = self.first;
    let last: u32 = (first + self.count).min(Self::PARTS);
    // The part that fills every face of the mip at once, for the mips past the third.
    let whole_part: u32 = if level == 3 { Self::FOURTH_PART } else { Self::PARTS - 1 };

    match level {
      0 => 0..0,
      1 => first.min(SkyPrefilter::FACES)..last.min(SkyPrefilter::FACES),
      2 => Self::get_third_faces(first)..Self::get_third_faces(last),
      _ if (first..last).contains(&whole_part) => 0..SkyPrefilter::FACES,
      _ => 0..0,
    }
  }

  /// Returns the number of faces of the third mip filled before `part`.
  fn get_third_faces(part: u32) -> u32 {
    match part.saturating_sub(SkyPrefilter::FACES) {
      0 => 0,
      1 => Self::THIRD_FIRST_FACES,
      _ => SkyPrefilter::FACES,
    }
  }
}
