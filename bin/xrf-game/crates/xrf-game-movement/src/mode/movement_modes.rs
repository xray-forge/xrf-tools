use xrf_game_objects::{StateDigest, StateHasher};

use crate::mode::fly_mode::FlyMode;
use crate::mode::walk_mode::WalkMode;

/// Settings of every mode, kept across switches; walking's come from the tree's `[actor]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovementModes {
  pub fly: FlyMode,
  pub walk: WalkMode,
}

impl StateDigest for MovementModes {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { fly, walk } = self;

    fly.digest(hasher);
    walk.digest(hasher);
  }
}
