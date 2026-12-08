use std::collections::hash_set;
use std::fmt::{self, Debug, Formatter};
use std::hash::Hash;
use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::map_hasher::MapHasher;

/// The standard library's set, built with the workspace's hasher: what [`HashSet`] holds.
#[expect(
  clippy::disallowed_types,
  reason = "the one place the standard set is named, with the workspace's hasher"
)]
pub type StdHashSet<T> = std::collections::HashSet<T, MapHasher>;

/// A set in no particular order, hashed with [`MapHasher`]: the workspace's hash set, in place of the standard
/// library's.
///
/// The standard set itself, wrapped as [`crate::HashMap`] wraps the map: built with `new`, `with_capacity`, `from` or
/// `collect`, every method the standard set's through `Deref`, at no cost over the bare set.
#[repr(transparent)]
pub struct HashSet<T>(StdHashSet<T>);

impl<T> HashSet<T> {
  /// An empty set, which allocates on its first insert.
  #[inline]
  #[must_use]
  pub const fn new() -> Self {
    Self(StdHashSet::with_hasher(MapHasher))
  }

  /// An empty set with room for at least `capacity` values before it reallocates.
  #[inline]
  #[must_use]
  pub fn with_capacity(capacity: usize) -> Self {
    Self(StdHashSet::with_capacity_and_hasher(capacity, MapHasher))
  }

  /// How many values it holds; a forwarder so the method also works as a path (`HashSet::len`).
  #[inline]
  #[must_use]
  pub fn len(&self) -> usize {
    self.0.len()
  }

  /// Whether it holds nothing; a forwarder so the method also works as a path (`HashSet::is_empty`).
  #[inline]
  #[must_use]
  pub fn is_empty(&self) -> bool {
    self.0.is_empty()
  }

  /// The standard set inside, for an interface that names it.
  #[inline]
  #[must_use]
  pub fn into_inner(self) -> StdHashSet<T> {
    self.0
  }
}

impl<T> Default for HashSet<T> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl<T> Deref for HashSet<T> {
  type Target = StdHashSet<T>;

  #[inline]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

impl<T> DerefMut for HashSet<T> {
  #[inline]
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.0
  }
}

impl<T: Clone> Clone for HashSet<T> {
  #[inline]
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }

  #[inline]
  fn clone_from(&mut self, source: &Self) {
    self.0.clone_from(&source.0);
  }
}

impl<T: Debug> Debug for HashSet<T> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    self.0.fmt(formatter)
  }
}

impl<T: Eq + Hash> PartialEq for HashSet<T> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.0 == other.0
  }
}

impl<T: Eq + Hash> Eq for HashSet<T> {}

impl<T: Eq + Hash> FromIterator<T> for HashSet<T> {
  #[inline]
  fn from_iter<I: IntoIterator<Item = T>>(iterator: I) -> Self {
    Self(StdHashSet::from_iter(iterator))
  }
}

impl<T: Eq + Hash, const N: usize> From<[T; N]> for HashSet<T> {
  #[inline]
  fn from(values: [T; N]) -> Self {
    Self::from_iter(values)
  }
}

impl<T: Eq + Hash> Extend<T> for HashSet<T> {
  #[inline]
  fn extend<I: IntoIterator<Item = T>>(&mut self, iterator: I) {
    self.0.extend(iterator);
  }
}

impl<'a, T: Eq + Hash + Copy + 'a> Extend<&'a T> for HashSet<T> {
  #[inline]
  fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iterator: I) {
    self.0.extend(iterator);
  }
}

impl<T> IntoIterator for HashSet<T> {
  type Item = T;
  type IntoIter = hash_set::IntoIter<T>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    self.0.into_iter()
  }
}

impl<'a, T> IntoIterator for &'a HashSet<T> {
  type Item = &'a T;
  type IntoIter = hash_set::Iter<'a, T>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    self.0.iter()
  }
}

impl<T: Serialize> Serialize for HashSet<T> {
  #[inline]
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    self.0.serialize(serializer)
  }
}

impl<'de, T: Deserialize<'de> + Eq + Hash> Deserialize<'de> for HashSet<T> {
  #[inline]
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    StdHashSet::deserialize(deserializer).map(Self)
  }
}

/// An array of unique values, as the standard set is.
#[cfg(feature = "typescript-bindings")]
impl<T: specta::Type> specta::Type for HashSet<T> {
  fn definition(types: &mut specta::Types) -> specta::datatype::DataType {
    #[expect(
      clippy::disallowed_types,
      reason = "described as the standard set, which Specta knows"
    )]
    <std::collections::HashSet<T> as specta::Type>::definition(types)
  }
}
