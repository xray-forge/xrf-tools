use std::sync::Arc;

use xrf_game_contract::Hit;
use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::ObjectRegistry;

/// Hit power modifier: given the registry, the hit and its power after armour and immunity, returns the power the
/// creature takes it with, before its condition's share and the bone's scale.
pub type HealthHitModifier = dyn Fn(&ObjectRegistry, &Hit, f32) -> f32 + Send + Sync;

/// Health's hooks, each holding a default that keeps the game's own numbers until a script replaces it.
#[derive(Clone, Debug)]
pub struct HealthHooks {
  /// A hit's power once armour and immunity weakened it, as the engine hands `_G.CBeforeHitAfterCalcs` the hit.
  pub after_hit_calcs: Hook<HealthHitModifier>,
}

impl Default for HealthHooks {
  /// Keeps the power.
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
  /// Lists every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self { after_hit_calcs } = self;

    vec![after_hit_calcs.get_listing()]
  }
}
