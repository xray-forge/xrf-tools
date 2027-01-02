use std::fmt::{self, Debug, Formatter};
use std::marker::PhantomData;

use serde::{Serialize, Serializer};
use xrf_definition::DefinitionKey;
use xrf_game_expression::ExpressionSource;

use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_bounds::DefinitionBounds;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_value_type::DefinitionValueType;

/// Name of a definition of kind `K`.
///
/// A load fails when nothing declares the name, so a reference in a loaded definition always has its target.
pub struct DefinitionReference<K: DefinitionKind> {
  name: String,
  kind: PhantomData<fn() -> K>,
}

impl<K: DefinitionKind> DefinitionReference<K> {
  pub fn get_name(&self) -> &str {
    &self.name
  }
}

impl<K: DefinitionKind> DefinitionValue for DefinitionReference<K> {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Reference(K::NAME)
  }

  fn parse(text: &str) -> Result<Self, String> {
    if text.is_empty() {
      return Err(format!("names no {}", K::NAME));
    }

    if ExpressionSource::split(text).is_some() {
      return Err(format!(
        "'{text}' reads a value, and only the name of a definition stands here"
      ));
    }

    Ok(Self {
      name: String::from(text),
      kind: PhantomData,
    })
  }

  fn stand_in(text: &str, _bounds: &DefinitionBounds) -> Option<Self> {
    (!K::IS_LOGIC).then(|| Self {
      name: String::from(text),
      kind: PhantomData,
    })
  }

  fn get_reference(&self) -> Option<DefinitionKey> {
    Some(DefinitionKey {
      kind: String::from(K::NAME),
      name: self.name.clone(),
    })
  }
}

// Implemented by hand, because a derive would require the same traits of `K`.
impl<K: DefinitionKind> Clone for DefinitionReference<K> {
  fn clone(&self) -> Self {
    Self {
      name: self.name.clone(),
      kind: PhantomData,
    }
  }
}

impl<K: DefinitionKind> Debug for DefinitionReference<K> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}.{}", K::NAME, self.name)
  }
}

impl<K: DefinitionKind> Serialize for DefinitionReference<K> {
  /// Serializes the name alone, as a definition file writes it.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&self.name)
  }
}

impl<K: DefinitionKind> PartialEq for DefinitionReference<K> {
  fn eq(&self, other: &Self) -> bool {
    self.name == other.name
  }
}

impl<K: DefinitionKind> Eq for DefinitionReference<K> {}
