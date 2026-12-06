use std::time::Duration;

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Digests integers as little-endian bytes.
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
  /// Writes as a `u64`, so digests do not depend on pointer width.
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
  /// Writes the bits, with every NaN as `f32::NAN`'s.
  fn digest(&self, hasher: &mut StateHasher) {
    let value: Self = if self.is_nan() { Self::NAN } else { *self };

    value.to_bits().digest(hasher);
  }
}

impl StateDigest for f64 {
  /// Writes the bits, with every NaN as `f64::NAN`'s.
  fn digest(&self, hasher: &mut StateHasher) {
    let value: Self = if self.is_nan() { Self::NAN } else { *self };

    value.to_bits().digest(hasher);
  }
}

impl StateDigest for Duration {
  /// Writes whole seconds, then nanoseconds.
  fn digest(&self, hasher: &mut StateHasher) {
    self.as_secs().digest(hasher);
    self.subsec_nanos().digest(hasher);
  }
}

impl StateDigest for str {
  /// Writes the byte length, then the bytes.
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
