use std::sync::Arc;

use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::loot::death_loot_plan::DeathLootPlan;

/// Death loot modifier: given the registry, the body and the loot the rules planned, returns the loot it gets, as
/// scripts change a corpse's drop (`death_manager`, `DropManager`).
pub type DeathLootModifier = dyn Fn(&ObjectRegistry, ObjectId, DeathLootPlan) -> DeathLootPlan + Send + Sync;

/// Death's hooks, each holding a default that keeps the game's own rules until a script replaces it.
#[derive(Clone, Debug)]
pub struct DeathHooks {
  /// The loot a dead stalker's body gets, asked once the rules planned it and before anything changes.
  pub loot: Hook<DeathLootModifier>,
}

impl Default for DeathHooks {
  /// Keeps the planned loot.
  fn default() -> Self {
    Self {
      loot: Hook::new(
        "death.loot",
        HookKind::Modifier,
        Arc::new(|_: &ObjectRegistry, _: ObjectId, plan: DeathLootPlan| plan),
      ),
    }
  }
}

impl DeathHooks {
  /// Lists every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self { loot } = self;

    vec![loot.get_listing()]
  }
}
