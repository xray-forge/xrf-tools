use std::sync::Arc;

use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::loot::death_loot_plan::DeathLootPlan;

/// Death loot modifier. It takes the registry, the body and the planned loot, and returns the loot the body gets.
///
/// Scripts change a corpse's drop with it (`death_manager`, `DropManager`).
pub type DeathLootModifier = dyn Fn(&ObjectRegistry, ObjectId, DeathLootPlan) -> DeathLootPlan + Send + Sync;

/// Body release guard. It takes the registry and the body of a dead stalker that the rules would release, and returns
/// whether it may be released.
///
/// Scripts keep a body with it (the known info of `canReleaseObjectCorpse`).
pub type DeathReleaseGuard = dyn Fn(&ObjectRegistry, ObjectId) -> bool + Send + Sync;

/// Script hooks of death. Each holds a default that keeps the game's own rules until a script replaces it.
#[derive(Clone, Debug)]
pub struct DeathHooks {
  /// Loot of a dead stalker's body. It runs once, after the rules planned the loot and before anything changes.
  pub loot: Hook<DeathLootModifier>,
  /// Whether a dead stalker's body may be released. It runs when the body is registered and again before its release.
  pub can_release: Hook<DeathReleaseGuard>,
}

impl Default for DeathHooks {
  /// Creates hooks that keep the planned loot and release every body the rules allow.
  fn default() -> Self {
    Self {
      loot: Hook::new(
        "death.loot",
        HookKind::Modifier,
        Arc::new(|_: &ObjectRegistry, _: ObjectId, plan: DeathLootPlan| plan),
      ),
      can_release: Hook::new(
        "death.can_release",
        HookKind::Guard,
        Arc::new(|_: &ObjectRegistry, _: ObjectId| true),
      ),
    }
  }
}

impl DeathHooks {
  /// Returns every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self { loot, can_release } = self;

    vec![loot.get_listing(), can_release.get_listing()]
  }
}
