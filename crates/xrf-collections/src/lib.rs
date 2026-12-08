#![doc = include_str!("../README.md")]

pub(crate) mod hash_map;
pub(crate) mod hash_set;
pub(crate) mod map_hasher;
pub(crate) mod ordered_map;
pub(crate) mod ordered_set;

#[cfg(test)]
mod tests;

/// `hashbrown`'s raw table, for an index keyed by hashes it computes itself.
pub use hashbrown;
/// `indexmap`'s entry and iterator types, which [`OrderedMap`] and [`OrderedSet`] hand out.
pub use indexmap;
/// A lock-free ring of one writer and one reader, for handing values to a real-time thread without a lock.
pub use rtrb;

pub use crate::hash_map::{HashMap, StdHashMap};
pub use crate::hash_set::{HashSet, StdHashSet};
pub use crate::map_hasher::MapHasher;
pub use crate::ordered_map::OrderedMap;
pub use crate::ordered_set::OrderedSet;
