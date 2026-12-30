use serde::Serialize;
use xrf_game_definition::Definition;

/// Push of a blow.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct BlowPush {
  /// Least speed at which it shoves the player.
  #[field(min = 0, unit = "metres a second")]
  pub player_shove: f32,
  /// Least speed at which it shoves any other creature.
  #[field(min = 0, unit = "metres a second")]
  pub creature_shove: f32,
  /// Least speed at which it knocks a body down.
  #[field(min = 0, unit = "metres a second")]
  pub knockdown: f32,
}
