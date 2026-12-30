use std::fmt::{self, Debug, Formatter};
use std::marker::PhantomData;

use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;

use crate::read::definition_field::DefinitionField;
use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;

/// Values under the names of definitions of kind `K`: `protection.burn = 0.1`, where `burn` is a damage type.
///
/// A load fails when nothing declares a name, as for a [`DefinitionReference`](crate::DefinitionReference).
pub struct DefinitionReferenceMap<K: DefinitionKind, T> {
  values: BTreeMap<String, T>,
  kind: PhantomData<fn() -> K>,
}

impl<K: DefinitionKind, T> DefinitionReferenceMap<K, T> {
  /// Creates a map without values.
  pub const fn new() -> Self {
    Self {
      values: BTreeMap::new(),
      kind: PhantomData,
    }
  }

  /// Returns the value under the definition `name`, or `None` for one left out.
  pub fn get(&self, name: &str) -> Option<&T> {
    self.values.get(name)
  }

  /// Returns each value with the name of its definition, by name.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &T)> {
    self.values.iter().map(|(name, value)| (name.as_str(), value))
  }

  pub fn is_empty(&self) -> bool {
    self.values.is_empty()
  }
}

impl<K: DefinitionKind, T: DefinitionValue> DefinitionField for DefinitionReferenceMap<K, T> {
  const PRESENCE: DefinitionPresence = DefinitionPresence::Optional;

  fn describe() -> DefinitionShape {
    DefinitionShape::ReferenceValues {
      kind: K::NAME,
      value: T::describe(),
    }
  }

  /// Checks the text of one value.
  fn check_text(text: &str) -> Result<(), String> {
    T::parse(text).map(|_| ())
  }

  fn read(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    reader.read_reference_values(field, K::NAME).map(Self::from)
  }
}

impl<K: DefinitionKind, T> From<BTreeMap<String, T>> for DefinitionReferenceMap<K, T> {
  fn from(values: BTreeMap<String, T>) -> Self {
    Self {
      values,
      kind: PhantomData,
    }
  }
}

// Implemented by hand, because a derive would require the same traits of `K`.
impl<K: DefinitionKind, T: Clone> Clone for DefinitionReferenceMap<K, T> {
  fn clone(&self) -> Self {
    Self::from(self.values.clone())
  }
}

impl<K: DefinitionKind, T: Debug> Debug for DefinitionReferenceMap<K, T> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    self.values.fmt(formatter)
  }
}

impl<K: DefinitionKind, T> Default for DefinitionReferenceMap<K, T> {
  fn default() -> Self {
    Self::new()
  }
}

impl<K: DefinitionKind, T: PartialEq> PartialEq for DefinitionReferenceMap<K, T> {
  fn eq(&self, other: &Self) -> bool {
    self.values == other.values
  }
}

impl<K: DefinitionKind, T: Serialize> Serialize for DefinitionReferenceMap<K, T> {
  /// Writes each value under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    self.values.serialize(serializer)
  }
}
