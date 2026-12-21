use std::sync::Arc;

use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::{ObjectId, ObjectRegistry};

/// Misfire chance modifier: given the registry, the weapon about to fire and the chance its condition gives, returns
/// the chance to draw against.
pub type WeaponMisfireModifier = dyn Fn(&ObjectRegistry, ObjectId, f32) -> f32 + Send + Sync;

/// The firearms' hooks, each holding a default that keeps the game's own choice until a script replaces it. What a
/// firearm did reaches scripts as callbacks after the step, not through a hook inside it.
#[derive(Clone, Debug)]
pub struct WeaponHooks {
  /// A shot's misfire chance, as a script's `xr_weapon_jam.GetConditionMisfireProbability` answers it for a stalker's.
  pub misfire: Hook<WeaponMisfireModifier>,
}

impl Default for WeaponHooks {
  /// Keeps the chance the condition gives.
  fn default() -> Self {
    Self {
      misfire: Hook::new(
        "weapon.misfire",
        HookKind::Modifier,
        Arc::new(|_: &ObjectRegistry, _: ObjectId, chance: f32| chance),
      ),
    }
  }
}

impl WeaponHooks {
  /// Lists every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self { misfire } = self;

    vec![misfire.get_listing()]
  }
}
