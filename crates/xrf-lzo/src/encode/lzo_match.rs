use crate::lzo_constants::{
  AFTER_RUN_DISTANCE_MAX, FAR_LENGTH_BITS, LENGTH_BASE, MIDDLE_DISTANCE_MAX, MIDDLE_LENGTH_BITS, NEAR_DISTANCE_MAX,
  NEAR_LENGTH_MAX, TRAILING_LITERALS_MAX,
};

/// Bytes repeated from earlier in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LzoMatch {
  pub(crate) length: usize,
  /// Distance back to the repeated bytes, at least 1.
  pub(crate) distance: usize,
}

impl LzoMatch {
  /// Returns whether this three-byte match, just past the near reach, takes two bytes because it follows a run of
  /// `literals`.
  pub(crate) fn is_after_run(&self, literals: usize) -> bool {
    self.length == LENGTH_BASE + 1
      && literals > TRAILING_LITERALS_MAX
      && self.distance > NEAR_DISTANCE_MAX
      && self.distance <= AFTER_RUN_DISTANCE_MAX
  }

  pub(crate) fn is_near(&self) -> bool {
    self.length <= NEAR_LENGTH_MAX && self.distance <= NEAR_DISTANCE_MAX
  }

  /// Returns the bytes the match saves over literals when it follows `literals` of them; 0 when it saves nothing.
  pub(crate) fn get_gain(&self, literals: usize) -> usize {
    let size: usize = if self.is_near() || self.is_after_run(literals) {
      2
    } else {
      let length_bits: usize = if self.distance <= MIDDLE_DISTANCE_MAX {
        MIDDLE_LENGTH_BITS
      } else {
        FAR_LENGTH_BITS
      };

      3 + (self.length - LENGTH_BASE).saturating_sub(length_bits).div_ceil(255)
    };

    self.length.saturating_sub(size)
  }
}
