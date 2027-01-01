use std::sync::Arc;

use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::{ObjectId, ObjectRegistry};

/// Misfire chance modifier. It takes the registry, the weapon about to fire and the chance of its condition, and
/// returns the chance to draw against.
pub type WeaponMisfireModifier = dyn Fn(&ObjectRegistry, ObjectId, f32) -> f32 + Send + Sync;

/// Script hooks of the firearms. Each holds a default that keeps the game's own choice until a script replaces it.
///
/// Scripts receive the actions of a firearm as callbacks after the step, not through a hook.
#[derive(Clone, Debug)]
pub struct WeaponHooks {
  /// Misfire chance of a shot of the weapon's own attack, X-Ray's script function
  /// `xr_weapon_jam.GetConditionMisfireProbability` for stalkers.
  pub misfire: Hook<WeaponMisfireModifier>,
}

impl Default for WeaponHooks {
  /// Creates hooks that keep the chance given by the condition.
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
  /// Returns every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self { misfire } = self;

    vec![misfire.get_listing()]
  }
}
