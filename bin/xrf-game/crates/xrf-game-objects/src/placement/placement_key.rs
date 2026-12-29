use std::borrow::Borrow;
use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

use crate::record::entity_name::EntityName;

/// Key of a placement, `<level>.<name>`, or the name alone off every level. It is the same in every game of one world,
/// so saves and tools name a placed object by it.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PlacementKey(Arc<str>);

impl StateSerialize for PlacementKey {
  /// Writes the text.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.0.write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    Arc::read(reader).map(Self)
  }
}

impl PlacementKey {
  /// Creates the key of the object `name` on `level`, each spelled as a definition's name: lowercase letters, digits,
  /// `_` and `-`, with `_` for any other character.
  ///
  /// # Errors
  ///
  /// Returns an error for an object without a name.
  pub fn new(level: Option<&str>, name: &str) -> XrfResult<Self> {
    if name.is_empty() {
      return Err(XrfError::invalid(format!(
        "A placement on level '{}' has no name to make its key of",
        level.unwrap_or("none")
      )));
    }

    let mut key: String = String::with_capacity(level.map_or(0, |level| level.len() + 1) + name.len());

    if let Some(level) = level {
      key.extend(level.chars().map(EntityName::normalize));
      key.push('.');
    }

    key.extend(name.chars().map(EntityName::normalize));

    Ok(Self(Arc::from(key)))
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }

  /// Returns the object's own name, without its level.
  pub fn get_name(&self) -> &str {
    self.0.split_once('.').map_or(&*self.0, |(_, name)| name)
  }
}

impl Borrow<str> for PlacementKey {
  fn borrow(&self) -> &str {
    &self.0
  }
}

impl Display for PlacementKey {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.0)
  }
}
