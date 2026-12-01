use std::time::Duration;

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Integers as their little-endian bytes.
macro_rules! digest_integers {
  ($($integer:ty),*) => {
    $(
      impl StateDigest for $integer {
        fn digest(&self, hasher: &mut StateHasher) {
          hasher.write_bytes(&self.to_le_bytes());
        }
      }
    )*
  };
}

digest_integers!(u8, u16, u32, u64, i8, i16, i32, i64);

impl StateDigest for usize {
  /// As a `u64`, so a digest does not depend on the machine's width.
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_length(*self);
  }
}

impl StateDigest for bool {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(u8::from(*self));
  }
}

impl StateDigest for f32 {
  /// By its bits, every NaN as `f32::NAN`'s.
  fn digest(&self, hasher: &mut StateHasher) {
    let value: Self = if self.is_nan() { Self::NAN } else { *self };

    value.to_bits().digest(hasher);
  }
}

impl StateDigest for f64 {
  /// By its bits, every NaN as `f64::NAN`'s.
  fn digest(&self, hasher: &mut StateHasher) {
    let value: Self = if self.is_nan() { Self::NAN } else { *self };

    value.to_bits().digest(hasher);
  }
}

impl StateDigest for Duration {
  /// Whole seconds, then nanoseconds.
  fn digest(&self, hasher: &mut StateHasher) {
    self.as_secs().digest(hasher);
    self.subsec_nanos().digest(hasher);
  }
}

impl StateDigest for str {
  /// Its length in bytes, then its bytes.
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_length(self.len());
    hasher.write_bytes(self.as_bytes());
  }
}

impl StateDigest for String {
  fn digest(&self, hasher: &mut StateHasher) {
    self.as_str().digest(hasher);
  }
}
