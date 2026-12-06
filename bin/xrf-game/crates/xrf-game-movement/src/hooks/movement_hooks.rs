use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_hooks::{HookKind, HookPoint, HookRegistry};
use xrf_game_objects::ObjectRegistry;

use crate::event::movement_jump::MovementJump;
use crate::event::movement_landing::MovementLanding;

/// Jump listener, reading the registry as the step left it.
pub type MovementJumpListener = dyn Fn(&ObjectRegistry, &MovementJump) + Send + Sync;

/// Landing listener, reading the registry as the step left it.
pub type MovementLandingListener = dyn Fn(&ObjectRegistry, &MovementLanding) + Send + Sync;

/// The player's movement hook points, registered with default behaviour and read back each walking step.
pub struct MovementHooks;

impl MovementHooks {
  /// The player jumped (monolith's `CActor_on_jump`); the default does nothing.
  pub const ON_JUMP: HookPoint<MovementJumpListener> = HookPoint::new("actor.on_jump", HookKind::Event);

  /// The player landed from a fall (monolith's `CActor_on_land`); the default does nothing.
  pub const ON_LAND: HookPoint<MovementLandingListener> = HookPoint::new("actor.on_land", HookKind::Event);

  /// Registers movement's points with their defaults.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a point is already registered.
  pub fn register(hooks: &mut HookRegistry) -> XrfResult<()> {
    hooks.register(
      &Self::ON_JUMP,
      Arc::new(|_: &ObjectRegistry, _: &MovementJump| {}) as Arc<MovementJumpListener>,
    )?;
    hooks.register(
      &Self::ON_LAND,
      Arc::new(|_: &ObjectRegistry, _: &MovementLanding| {}) as Arc<MovementLandingListener>,
    )
  }

  /// Creates a registry with only movement's points, for tests and tools.
  ///
  /// # Errors
  ///
  /// Returns an invalid error on a duplicate point, which a fresh registry never has.
  pub fn of_defaults() -> XrfResult<HookRegistry> {
    let mut hooks: HookRegistry = HookRegistry::default();

    Self::register(&mut hooks)?;

    Ok(hooks)
  }
}
