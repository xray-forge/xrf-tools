use std::sync::Arc;

use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::ObjectRegistry;

use crate::event::movement_jump::MovementJump;
use crate::event::movement_landing::MovementLanding;

/// Jump listener, reading the registry as the step left it.
pub type MovementJumpListener = dyn Fn(&ObjectRegistry, &MovementJump) + Send + Sync;

/// Landing listener, reading the registry as the step left it.
pub type MovementLandingListener = dyn Fn(&ObjectRegistry, &MovementLanding) + Send + Sync;

/// The player's movement hooks, each doing nothing until a script replaces it, called each walking step.
#[derive(Clone, Debug)]
pub struct MovementHooks {
  /// The player jumped (monolith's `CActor_on_jump`).
  pub on_jump: Hook<MovementJumpListener>,
  /// The player landed from a fall (monolith's `CActor_on_land`).
  pub on_land: Hook<MovementLandingListener>,
}

impl Default for MovementHooks {
  fn default() -> Self {
    Self {
      on_jump: Hook::new(
        "actor.on_jump",
        HookKind::Event,
        Arc::new(|_: &ObjectRegistry, _: &MovementJump| {}),
      ),
      on_land: Hook::new(
        "actor.on_land",
        HookKind::Event,
        Arc::new(|_: &ObjectRegistry, _: &MovementLanding| {}),
      ),
    }
  }
}

impl MovementHooks {
  /// Lists every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self { on_jump, on_land } = self;

    vec![on_jump.get_listing(), on_land.get_listing()]
  }
}
