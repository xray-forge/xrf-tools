/// The hasher every map and set in the workspace builds with: `rustc-hash`'s Fx, several times faster than the
/// standard library's SipHash on the names, indices and positions the workspace keys by (`benches/maps.rs`).
///
/// Fx gives up SipHash's resistance to keys chosen to collide. Every key here comes from a file the user opened or a
/// name the tools made, never from a network peer, so nothing chooses them against the hasher. A re-export rather than
/// an alias, so the unit value builds a map (`with_capacity_and_hasher(n, MapHasher)`) and hashes one key
/// (`MapHasher.hash_one(key)`).
pub use rustc_hash::FxBuildHasher as MapHasher;
