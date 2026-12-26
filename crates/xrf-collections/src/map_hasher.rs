/// Hasher of every map and set in the workspace: `xrf-hash`'s Fx, faster than the standard library's SipHash on names,
/// indices and positions.
///
/// Fx does not resist keys chosen to collide, so do not key a map by data from a network peer. The unit value builds a
/// map (`with_capacity_and_hasher(n, MapHasher)`) and hashes one key (`MapHasher.hash_one(key)`).
pub use xrf_hash::FxBuildHasher as MapHasher;
