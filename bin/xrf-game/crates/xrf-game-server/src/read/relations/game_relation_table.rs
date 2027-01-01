use xrf_game_definition::DefinitionKind;
use xrf_game_relations::{FactionKind, RelationDefinitions, RelationTable, SpeciesKind};

/// Table of relations that a read asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameRelationTable {
  Factions,
  Species,
}

impl GameRelationTable {
  /// Returns the kind of definitions the table is of.
  pub(crate) const fn get_kind(self) -> &'static str {
    match self {
      Self::Factions => FactionKind::NAME,
      Self::Species => SpeciesKind::NAME,
    }
  }

  /// Returns the table of `definitions`.
  pub(crate) const fn get(self, definitions: &RelationDefinitions) -> &RelationTable {
    match self {
      Self::Factions => &definitions.factions,
      Self::Species => &definitions.species,
    }
  }
}
