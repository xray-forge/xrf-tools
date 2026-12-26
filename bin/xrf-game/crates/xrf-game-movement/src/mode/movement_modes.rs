use serde::Serialize;

use crate::mode::fly_mode::FlyMode;
use crate::mode::walk_mode::WalkMode;

/// Settings of flying and walking, kept across switches. Walking's come from the tree's `[actor]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct MovementModes {
  pub fly: FlyMode,
  pub walk: WalkMode,
}
