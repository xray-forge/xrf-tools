use std::sync::Arc;

use xrf_game_contract::Hit;
use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::ObjectRegistry;

/// Hit power modifier. It takes the registry, the hit and its power after armour, immunity and the damage taken, and
/// returns the power the creature takes. The condition's share and the bone's scale apply afterwards.
pub type HealthHitModifier = dyn Fn(&ObjectRegistry, &Hit, f32) -> f32 + Send + Sync;

/// Script hooks of health. Each holds a default that keeps the game's own numbers until a script replaces it.
#[derive(Clone, Debug)]
pub struct HealthHooks {
  /// Power of a hit after armour, immunity and the damage taken, where X-Ray calls `_G.CBeforeHitAfterCalcs`.
  pub after_hit_calcs: Hook<HealthHitModifier>,
}

impl Default for HealthHooks {
  /// Creates hooks that keep the power.
  fn default() -> Self {
    Self {
      after_hit_calcs: Hook::new(
        "health.hit",
        HookKind::Modifier,
        Arc::new(|_: &ObjectRegistry, _: &Hit, power: f32| power),
      ),
    }
  }
}

impl HealthHooks {
  /// Returns every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self { after_hit_calcs } = self;

    vec![after_hit_calcs.get_listing()]
  }
}
