use crate::digest::state_hasher::StateHasher;

/// Game state part fed into a [`StateHasher`], so equal states digest the same and different ones almost surely do not.
/// Encoding is fixed: little-endian integers (`usize` as `u64`), floats by bits with one canonical NaN, `Duration` as
/// seconds then nanoseconds, text and sequences length-prefixed, `Option` and enums tagged by explicit numbers, and
/// only ordered collections. Structs destructure every field without `..`, so a new field fails to build until digested
/// or ignored with a reason; any change to the encoding invalidates existing recordings.
pub trait StateDigest {
  /// Feeds every digested value of `self` into `hasher`.
  fn digest(&self, hasher: &mut StateHasher);
}
