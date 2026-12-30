use serde::{Deserialize, Serialize};
use xrf_game_objects::EntityName;
use xrf_math::glam::Vec3;

/// Sets off the blast of `entity`, such as a grenade or a gas tank, at `position` in engine space. The
/// player owns it, as if thrown by them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameBlastCommand {
  pub entity: EntityName,
  pub position: Vec3,
}
