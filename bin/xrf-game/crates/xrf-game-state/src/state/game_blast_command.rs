use serde::{Deserialize, Serialize};
use xrf_math::glam::Vec3;

/// Sets off the blast of the exploding `section`, such as a grenade or a gas tank, at `position` in engine space. The
/// player owns it, as if thrown by them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameBlastCommand {
  pub section: String,
  pub position: Vec3,
}
