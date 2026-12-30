use xrf_game_definition::DefinitionId;
use xrf_game_serialization::StateKey;

/// Id of a slot in the game's `SlotDefinitions`. The index holds only within one game.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SlotId(StateKey);

impl DefinitionId for SlotId {
  const SPACE: &'static str = "slots";

  fn from_key(key: StateKey) -> Self {
    Self(key)
  }

  fn get_key(self) -> StateKey {
    self.0
  }
}
