use std::borrow::Borrow;
use std::collections::hash_map;
use std::fmt::{self, Debug, Formatter};
use std::hash::Hash;
use std::ops::{Deref, DerefMut, Index};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::map_hasher::MapHasher;

/// Standard library map with the workspace's hasher, held by [`HashMap`].
#[expect(
  clippy::disallowed_types,
  reason = "the one place the standard map is named, with the workspace's hasher"
)]
pub type StdHashMap<K, V> = std::collections::HashMap<K, V, MapHasher>;

/// Map in no particular order, hashed with [`MapHasher`]. It replaces the standard library's map in the workspace.
///
/// It wraps the standard map, whose methods are reached through `Deref`, and the entry and iterator types are the
/// standard ones in [`crate::hash_map`]. The wrapper adds no cost and crosses to TypeScript as a record.
#[repr(transparent)]
pub struct HashMap<K, V>(StdHashMap<K, V>);

impl<K, V> HashMap<K, V> {
  /// Creates an empty map, which allocates on its first insert.
  #[inline]
  #[must_use]
  pub const fn new() -> Self {
    Self(StdHashMap::with_hasher(MapHasher))
  }

  /// Creates an empty map with room for at least `capacity` entries.
  #[inline]
  #[must_use]
  pub fn with_capacity(capacity: usize) -> Self {
    Self(StdHashMap::with_capacity_and_hasher(capacity, MapHasher))
  }

  /// Returns the keys, consuming the map, which `Deref` cannot do.
  #[inline]
  pub fn into_keys(self) -> hash_map::IntoKeys<K, V> {
    self.0.into_keys()
  }

  /// Returns the values, consuming the map.
  #[inline]
  pub fn into_values(self) -> hash_map::IntoValues<K, V> {
    self.0.into_values()
  }

  /// Returns the number of entries. Forwarded so the path `HashMap::len` also works.
  #[inline]
  #[must_use]
  pub fn len(&self) -> usize {
    self.0.len()
  }

  /// Returns whether the map is empty. Forwarded so the path `HashMap::is_empty` also works.
  #[inline]
  #[must_use]
  pub fn is_empty(&self) -> bool {
    self.0.is_empty()
  }

  /// Returns the standard map inside, for an interface that names it.
  #[inline]
  #[must_use]
  pub fn into_inner(self) -> StdHashMap<K, V> {
    self.0
  }
}

impl<K, V> Default for HashMap<K, V> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl<K, V> Deref for HashMap<K, V> {
  type Target = StdHashMap<K, V>;

  #[inline]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

impl<K, V> DerefMut for HashMap<K, V> {
  #[inline]
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.0
  }
}

impl<K: Clone, V: Clone> Clone for HashMap<K, V> {
  #[inline]
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }

  #[inline]
  fn clone_from(&mut self, source: &Self) {
    self.0.clone_from(&source.0);
  }
}

impl<K: Debug, V: Debug> Debug for HashMap<K, V> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    self.0.fmt(formatter)
  }
}

impl<K: Eq + Hash, V: PartialEq> PartialEq for HashMap<K, V> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.0 == other.0
  }
}

impl<K: Eq + Hash, V: Eq> Eq for HashMap<K, V> {}

impl<K: Eq + Hash, V> FromIterator<(K, V)> for HashMap<K, V> {
  #[inline]
  fn from_iter<I: IntoIterator<Item = (K, V)>>(iterator: I) -> Self {
    Self(StdHashMap::from_iter(iterator))
  }
}

impl<K: Eq + Hash, V, const N: usize> From<[(K, V); N]> for HashMap<K, V> {
  #[inline]
  fn from(entries: [(K, V); N]) -> Self {
    Self::from_iter(entries)
  }
}

impl<K: Eq + Hash, V> Extend<(K, V)> for HashMap<K, V> {
  #[inline]
  fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, iterator: I) {
    self.0.extend(iterator);
  }
}

impl<'a, K: Eq + Hash + Copy, V: Copy> Extend<(&'a K, &'a V)> for HashMap<K, V> {
  #[inline]
  fn extend<I: IntoIterator<Item = (&'a K, &'a V)>>(&mut self, iterator: I) {
    self.0.extend(iterator);
  }
}

impl<K, V> IntoIterator for HashMap<K, V> {
  type Item = (K, V);
  type IntoIter = hash_map::IntoIter<K, V>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    self.0.into_iter()
  }
}

impl<'a, K, V> IntoIterator for &'a HashMap<K, V> {
  type Item = (&'a K, &'a V);
  type IntoIter = hash_map::Iter<'a, K, V>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    self.0.iter()
  }
}

impl<'a, K, V> IntoIterator for &'a mut HashMap<K, V> {
  type Item = (&'a K, &'a mut V);
  type IntoIter = hash_map::IterMut<'a, K, V>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    self.0.iter_mut()
  }
}

impl<K: Eq + Hash + Borrow<Q>, Q: Eq + Hash + ?Sized, V> Index<&Q> for HashMap<K, V> {
  type Output = V;

  /// # Panics
  ///
  /// Panics when `key` is not in the map, as the standard map does.
  #[inline]
  fn index(&self, key: &Q) -> &V {
    &self.0[key]
  }
}

impl<K: Serialize, V: Serialize> Serialize for HashMap<K, V> {
  #[inline]
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    self.0.serialize(serializer)
  }
}

impl<'de, K: Deserialize<'de> + Eq + Hash, V: Deserialize<'de>> Deserialize<'de> for HashMap<K, V> {
  #[inline]
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    StdHashMap::deserialize(deserializer).map(Self)
  }
}

/// Described as a record, as the standard map is.
#[cfg(feature = "typescript-bindings")]
impl<K: specta::Type, V: specta::Type> specta::Type for HashMap<K, V> {
  fn definition(types: &mut specta::Types) -> specta::datatype::DataType {
    #[expect(
      clippy::disallowed_types,
      reason = "described as the standard map, which Specta knows"
    )]
    <std::collections::HashMap<K, V> as specta::Type>::definition(types)
  }
}
