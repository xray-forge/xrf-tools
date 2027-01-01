use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use xrf_error::XrfResult;
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

/// Name of an entity definition, which says what the objects made from it are.
///
/// A name may have dots, as `my_mod.vest` has. X-Ray's configs name the same entities by their sections, whose dots a
/// definition's name has as underscores.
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
  /// Reads the name of a definition, as [`Self::new`] does.
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    String::deserialize(deserializer).map(|text| Self::new(&text))
  }
}

impl EntityName {
  /// Creates the name of the entity whose definition `text` names: in lowercase letters, digits, `_`, `-` and dots,
  /// with `_` for any other character.
  pub fn new(text: &str) -> Self {
    let spell = |character: char| match character {
      '.' => '.',
      character => Self::normalize(character),
    };

    Self(text.trim().chars().map(spell).collect::<String>().into())
  }

  /// Creates the name of the entity that the config section `section` became, with `_` for a dot too.
  pub fn of_section(section: &str) -> Self {
    Self(section.trim().chars().map(Self::normalize).collect::<String>().into())
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }

  /// Returns `character` as one part of a definition's name, between dots, spells it.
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
