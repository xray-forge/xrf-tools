use crate::lzo_constants::{
  AFTER_RUN_DISTANCE_MAX, FAR_LENGTH_BITS, LENGTH_BASE, MIDDLE_DISTANCE_MAX, MIDDLE_LENGTH_BITS, NEAR_DISTANCE_MAX,
  NEAR_LENGTH_MAX, TRAILING_LITERALS_MAX,
};

/// Bytes repeated from earlier in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LzoMatch {
  pub(crate) length: usize,
  /// How far back they lie, at least one.
  pub(crate) distance: usize,
}

impl LzoMatch {
  /// Whether `literals` before it let a match of three bytes just past a near one's reach take two bytes.
  pub(crate) fn is_after_run(&self, literals: usize) -> bool {
    self.length == LENGTH_BASE + 1
      && literals > TRAILING_LITERALS_MAX
      && self.distance > NEAR_DISTANCE_MAX
      && self.distance <= AFTER_RUN_DISTANCE_MAX
  }

  pub(crate) fn is_near(&self) -> bool {
    self.length <= NEAR_LENGTH_MAX && self.distance <= NEAR_DISTANCE_MAX
  }

  /// Bytes it saves over writing them as they are, where `literals` come before it; nought where it costs as much.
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
