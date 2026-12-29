use serde::{Serialize, Serializer};
use xrf_game_definition::{DefinitionFields, DefinitionPart, DefinitionReader, DefinitionSchema};

use crate::difficulty::difficulty_values::DifficultyValues;

/// Named set of a difficulty's values. It is checked as [`DifficultyValues`] and kept as written, so that a game can
/// change some of the values and have them all read again.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DifficultyPreset {
  pub fields: DefinitionFields,
}

impl DefinitionPart for DifficultyPreset {
  fn describe() -> &'static DefinitionSchema {
    DifficultyValues::describe()
  }

  fn read(reader: &mut DefinitionReader<'_>) -> Option<Self> {
    DifficultyValues::read(reader)?;

    Some(Self {
      fields: reader.list_fields().into_declared::<DifficultyValues>(),
    })
  }
}

impl Serialize for DifficultyPreset {
  /// Serializes the values as one text, as a definition file writes them in braces.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&self.fields)
  }
}
