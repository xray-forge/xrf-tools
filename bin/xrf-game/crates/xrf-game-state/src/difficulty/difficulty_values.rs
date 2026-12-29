use xrf_game_death::LootCountsKind;
use xrf_game_definition::{Definition, DefinitionReference};

/// Values that difficulties set, each for the system that reads it. The game's are those of every preset chosen, with
/// the ones set by hand over them.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct DifficultyValues {
  /// Multiplier of the hit power of the player's shots.
  #[field(default = 1.0, min = 0)]
  pub damage_dealt: f32,
  /// Counts of what dead stalkers drop. Those named `default` count what they leave out, and everything without them.
  pub death_loot: Option<DefinitionReference<LootCountsKind>>,
}

impl Default for DifficultyValues {
  /// Returns the values of a game that has no difficulty, which are the defaults of the fields.
  fn default() -> Self {
    Self {
      damage_dealt: 1.0,
      death_loot: None,
    }
  }
}
