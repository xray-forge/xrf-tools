use xrf_game_definition::DefinitionId;
use xrf_game_serialization::StateKey;

/// Id of a species in the game's `RelationDefinitions`. A creature's entity gives its species, so no save holds one.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SpeciesId(StateKey);

impl DefinitionId for SpeciesId {
  const SPACE: &'static str = "species";

  fn from_key(key: StateKey) -> Self {
    Self(key)
  }

  fn get_key(self) -> StateKey {
    self.0
  }
}
