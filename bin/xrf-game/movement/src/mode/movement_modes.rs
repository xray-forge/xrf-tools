use xrf_game_objects::{StateDigest, StateHasher};

use crate::mode::fly_mode::FlyMode;
use crate::mode::walk_mode::WalkMode;

/// How each mode moves, kept whichever the player is in, so switching between them keeps what the game read for each:
/// walking's from the tree's `[actor]`.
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
