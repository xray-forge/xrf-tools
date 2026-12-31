use serde::{Deserialize, Serialize};
use xrf_game_objects::EntityName;

/// Throws a new object of `entity`, a projectile such as a grenade, from the player's eye along the view at `speed` in
/// metres a second, on top of the player's own velocity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameThrowCommand {
  pub entity: EntityName,
  pub speed: f32,
}

impl GameThrowCommand {
  /// Greatest speed of a throw in metres a second.
  pub const MAX_SPEED: f32 = 200.0;
}
