use serde::Serialize;
use xrf_game_definition::Definition;

/// Push of a shot.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct ShotPush {
  /// Least speed at which it shoves a creature.
  #[field(min = 0, unit = "metres a second")]
  pub creature_shove: f32,
  /// Least speed at which it knocks a creature down.
  #[field(min = 0, unit = "metres a second")]
  pub knockdown: f32,
}
