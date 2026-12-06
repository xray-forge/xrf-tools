use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_hooks::{HookKind, HookPoint, HookRegistry};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::event::weapon_event::WeaponEvent;

/// Misfire chance modifier: given the registry, the weapon about to fire and the chance its condition gives, returns the
/// chance to draw against.
pub type WeaponMisfireModifier = dyn Fn(&ObjectRegistry, ObjectId, f32) -> f32 + Send + Sync;

/// Weapon listener: told each thing a firearm did, after the step did it.
pub type WeaponListener = dyn Fn(&ObjectRegistry, &WeaponEvent) + Send + Sync;

/// Hook points of firearms, registered with defaults that keep the game's own choice.
pub struct WeaponHooks;

impl WeaponHooks {
  /// A shot's misfire chance, as monolith asks `xr_weapon_jam.GetConditionMisfireProbability` for a stalker's.
  pub const MISFIRE: HookPoint<WeaponMisfireModifier> = HookPoint::new("weapon.misfire", HookKind::Modifier);

  /// Each thing a firearm did, as `eOnWeaponFired`, `eOnWeaponJammed` and the hud motion callbacks tell scripts.
  pub const ON_EVENT: HookPoint<WeaponListener> = HookPoint::new("weapon.on_event", HookKind::Event);

  /// Registers the points with defaults keeping the chance and hearing nothing.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a point is already registered.
  pub fn register(hooks: &mut HookRegistry) -> XrfResult<()> {
    hooks.register(
      &Self::MISFIRE,
      Arc::new(|_: &ObjectRegistry, _: ObjectId, chance: f32| chance) as Arc<WeaponMisfireModifier>,
    )?;
    hooks.register(
      &Self::ON_EVENT,
      Arc::new(|_: &ObjectRegistry, _: &WeaponEvent| {}) as Arc<WeaponListener>,
    )?;

    Ok(())
  }

  /// Creates a registry with only these points, for tests and tools.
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
