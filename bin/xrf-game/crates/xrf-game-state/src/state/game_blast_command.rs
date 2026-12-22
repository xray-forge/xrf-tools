use serde::{Deserialize, Serialize};
use xrf_math::glam::Vec3;

/// Sets off the blast exploding section `section` makes, as a grenade or a gas tank, at `position` in engine space, the
/// player's own as if it threw it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameBlastCommand {
  pub section: String,
  pub position: Vec3,
}
