use xrf_game_definition::{DefinitionId, DefinitionKind};
use xrf_game_relations::{FactionKind, RelationDefinitions, RelationPair, RelationTable, SpeciesKind};

/// Table of relations that a read asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameRelationTable {
  Factions,
  Species,
}

impl GameRelationTable {
  /// Lists the name of every definition of the table in `definitions`.
  pub(crate) fn list_names(self, definitions: &RelationDefinitions) -> Vec<&str> {
    match self {
      Self::Factions => definitions.factions.iter_names().collect(),
      Self::Species => definitions.species.iter_names().collect(),
    }
  }

  /// Finds the pair of `holder` and `target` by their names.
  ///
  /// # Errors
  ///
  /// Returns the reason for a name that nothing declares.
  pub(crate) fn find_pair(
    self,
    definitions: &RelationDefinitions,
    holder: &str,
    target: &str,
  ) -> Result<RelationPair, String> {
    match self {
      Self::Factions => {
        let find = |name: &str| Self::find(&definitions.factions, FactionKind::NAME, name);

        Ok(RelationPair::Factions(find(holder)?, find(target)?))
      }
      Self::Species => {
        let find = |name: &str| Self::find(&definitions.species, SpeciesKind::NAME, name);

        Ok(RelationPair::Species(find(holder)?, find(target)?))
      }
    }
  }

  fn find<I: DefinitionId>(table: &RelationTable<I>, kind: &str, name: &str) -> Result<I, String> {
    table.find(name).ok_or_else(|| {
      let advice: String = table
        .find_closest(name)
        .map(|closest| format!("; did you mean '{closest}'?"))
        .unwrap_or_default();

      format!("Nothing declares [{kind}.{name}]{advice}")
    })
  }
}
