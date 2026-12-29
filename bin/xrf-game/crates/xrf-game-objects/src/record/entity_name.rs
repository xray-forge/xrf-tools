use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use xrf_error::XrfResult;
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

/// Name of an entity definition, which says what the objects made from it are.
///
/// Configs name the same entities with dots and capitals, so every name is respelled as definitions are when created,
/// and two spellings of one entity are equal.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EntityName(Arc<str>);

impl StateSerialize for EntityName {
  /// Writes the text.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.0.write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    Arc::read(reader).map(Self)
  }
}

impl Serialize for EntityName {
  /// Writes the text.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&self.0)
  }
}

impl<'de> Deserialize<'de> for EntityName {
  /// Reads text in any spelling.
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    String::deserialize(deserializer).map(|text| Self::new(&text))
  }
}

impl EntityName {
  /// Creates the name of the entity that `text` spells: in lowercase letters, digits, `_` and `-`, with `_` for any
  /// other character.
  pub fn new(text: &str) -> Self {
    Self(text.trim().chars().map(Self::normalize).collect::<String>().into())
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }

  /// Returns `character` as a definition's name spells it.
  pub(crate) fn normalize(character: char) -> char {
    match character.to_ascii_lowercase() {
      allowed @ ('a'..='z' | '0'..='9' | '_' | '-') => allowed,
      _ => '_',
    }
  }
}

impl Display for EntityName {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.pad(&self.0)
  }
}
