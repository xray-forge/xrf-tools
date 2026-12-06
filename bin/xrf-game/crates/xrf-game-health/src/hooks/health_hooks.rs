use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_hooks::{HookKind, HookPoint, HookRegistry};
use xrf_game_objects::ObjectRegistry;

use crate::hit::creature_hit::CreatureHit;

/// Hit power modifier: given the registry, the hit and its power after armour and immunity, returns the power the
/// creature takes it with, before its condition's share and the bone's scale.
pub type HealthHitModifier = dyn Fn(&ObjectRegistry, &CreatureHit, f32) -> f32 + Send + Sync;

/// Hook points of health, registered with defaults that keep the game's own numbers.
pub struct HealthHooks;

impl HealthHooks {
  /// A hit's power once armour and immunity weakened it, as monolith hands `_G.CBeforeHitAfterCalcs` the hit.
  pub const HIT: HookPoint<HealthHitModifier> = HookPoint::new("health.hit", HookKind::Modifier);

  /// Registers the point with a default keeping the power.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the point is already registered.
  pub fn register(hooks: &mut HookRegistry) -> XrfResult<()> {
    hooks.register(
      &Self::HIT,
      Arc::new(|_: &ObjectRegistry, _: &CreatureHit, power: f32| power) as Arc<HealthHitModifier>,
    )
  }

  /// Creates a registry with only this point, for tests and tools.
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
