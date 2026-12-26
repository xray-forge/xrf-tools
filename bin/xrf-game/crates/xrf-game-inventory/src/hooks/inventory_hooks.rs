use std::sync::Arc;

use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::hooks::inventory_drop::InventoryDrop;

/// Item use guard. It takes the registry, the owner and the item, and returns whether the owner may use the item now.
pub type InventoryUseGuard = dyn Fn(&ObjectRegistry, ObjectId, ObjectId) -> bool + Send + Sync;

/// Search guard. It takes the registry, the owner and the holder searched, and returns whether the owner may search
/// now.
///
/// Scripts close a body with it (`deadbody_closed`), or keep items out of one (`deadbody_can_take`).
pub type InventorySearchGuard = dyn Fn(&ObjectRegistry, ObjectId, ObjectId) -> bool + Send + Sync;

/// Drop guard. It takes the registry and the drop with the game's own decision, and returns whether the drop goes
/// ahead.
pub type InventoryDropGuard = dyn Fn(&ObjectRegistry, InventoryDrop) -> bool + Send + Sync;

/// Script hooks of the inventory. Each holds a default that keeps the game's own rules until a script replaces it.
#[derive(Clone, Debug)]
pub struct InventoryHooks {
  /// Guard of a use that passed the inventory's checks. A refusal leaves the item and its owner unchanged.
  ///
  /// X-Ray calls `_G.CInventory__eat` after the effects of the use, so its refusal only keeps the menu's item.
  pub before_use: Hook<InventoryUseGuard>,
  /// Guard of a search of a box or a body. It runs once for each command, before items move in or out.
  pub before_search: Hook<InventorySearchGuard>,
  /// Guard of a drop by an owner's command. It runs once for each command, before anything moves.
  ///
  /// Its result replaces the game's rule, so it may allow a drop that the rule refuses.
  pub before_drop: Hook<InventoryDropGuard>,
}

impl Default for InventoryHooks {
  /// Creates hooks that allow every use, every search and every drop the game's rule allows.
  fn default() -> Self {
    Self {
      before_use: Hook::new(
        "inventory.use",
        HookKind::Guard,
        Arc::new(|_: &ObjectRegistry, _: ObjectId, _: ObjectId| true),
      ),
      before_search: Hook::new(
        "inventory.search",
        HookKind::Guard,
        Arc::new(|_: &ObjectRegistry, _: ObjectId, _: ObjectId| true),
      ),
      before_drop: Hook::new(
        "inventory.drop",
        HookKind::Guard,
        Arc::new(|_: &ObjectRegistry, drop: InventoryDrop| drop.is_allowed),
      ),
    }
  }
}

impl InventoryHooks {
  /// Returns every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self {
      before_use,
      before_search,
      before_drop,
    } = self;

    vec![
      before_use.get_listing(),
      before_search.get_listing(),
      before_drop.get_listing(),
    ]
  }
}
