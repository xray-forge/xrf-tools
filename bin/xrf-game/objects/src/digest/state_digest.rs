use crate::digest::state_hasher::StateHasher;

/// A part of the game's state that feeds its values into a [`StateHasher`], so two states that agree digest the same
/// and two that differ almost surely do not. Each kind of value is written one fixed way:
///
/// - An integer as its little-endian bytes; a `usize` as a `u64`'s. A `bool` as one byte, 0 or 1.
/// - A float as its bits (`to_bits`), so `-0.0` and `0.0` digest apart: they are different values a later step may
///   read differently (`atan2` of a negative zero turns the other way), and a replay that repeats the steps makes the
///   same sign. Every NaN digests as `f32::NAN`'s or `f64::NAN`'s bits, its payload not promised alike by every
///   machine; the state holds no NaN, and one there is read as one value, not as noise.
/// - A `Duration` as its whole seconds, then its nanoseconds.
/// - Text as its length in bytes, then its bytes.
/// - An `Option` as a tag, 0 for none and 1 for some, then the value it holds.
/// - A sequence (a slice, a `Vec`, an ordered set or map) as its length, then its items in order; a map's item is its
///   key, then its value. Only ordered sets and maps are digested: a hash map's order differs from run to run.
/// - A tuple and a fixed-size array as their items in order, their length being their type's.
/// - An enum as a tag its implementation writes out for each variant ([`StateHasher::write_tag`]), then its fields.
///
/// A struct's implementation is a list of its fields: it destructures `self` with every field named and no `..`, so a
/// field added does not build until it is digested or bound to `_` with why it is left out. A table digests its rows in
/// id order. Whatever moves what reaches the hasher moves every digest, so a recording made before no longer matches.
pub trait StateDigest {
  /// Feeds every value of `self` the digest covers into `hasher`.
  fn digest(&self, hasher: &mut StateHasher);
}
