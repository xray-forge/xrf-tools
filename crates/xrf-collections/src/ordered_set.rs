use indexmap::IndexSet;

use crate::map_hasher::MapHasher;

/// A set that keeps its values in the order they were first inserted. Hashed with [`MapHasher`]; build one with
/// `OrderedSet::default()`.
pub type OrderedSet<T> = IndexSet<T, MapHasher>;
