use indexmap::IndexMap;

use crate::map_hasher::MapHasher;

/// Map that keeps its keys in insertion order, hashed with [`MapHasher`], so a file can be written back in the order it
/// was read.
///
/// Build one with `OrderedMap::default()` or `OrderedMap::with_capacity_and_hasher(n, MapHasher)`: `new` and
/// `with_capacity` exist only for the standard library's hasher. The entry and iterator types are in
/// `xrf_collections::indexmap::map`.
pub type OrderedMap<K, V> = IndexMap<K, V, MapHasher>;
