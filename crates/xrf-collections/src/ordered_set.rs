use indexmap::IndexSet;

use crate::map_hasher::MapHasher;

/// Set that keeps its values in insertion order, hashed with [`MapHasher`]. Build one with `OrderedSet::default()`.
pub type OrderedSet<T> = IndexSet<T, MapHasher>;
