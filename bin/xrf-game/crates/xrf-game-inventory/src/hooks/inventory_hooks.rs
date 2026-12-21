use std::sync::Arc;

use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::hooks::inventory_drop::InventoryDrop;

/// Item use guard: given the registry, the owner and the item, returns whether the owner may use it now.
pub type InventoryUseGuard = dyn Fn(&ObjectRegistry, ObjectId, ObjectId) -> bool + Send + Sync;

/// Search guard: given the registry, the owner and the holder searched, returns whether the owner may search it
/// now, as scripts close a body (`deadbody_closed`) or keep things out of it (`deadbody_can_take`).
pub type InventorySearchGuard = dyn Fn(&ObjectRegistry, ObjectId, ObjectId) -> bool + Send + Sync;

/// Drop guard: given the registry and the drop with the game's own answer to it, returns whether it goes ahead, as a
/// quest may have the player lay its item down.
pub type InventoryDropGuard = dyn Fn(&ObjectRegistry, InventoryDrop) -> bool + Send + Sync;

/// The inventory's hooks, each holding a default that keeps the game's own rules until a script replaces it.
#[derive(Clone, Debug)]
pub struct InventoryHooks {
  /// Whether a checked use goes ahead, asked before its effects apply. The engine asks `_G.CInventory__eat` after them,
  /// so its refusal only keeps the menu's item; asked first, a refusal leaves the item and its owner untouched.
  pub before_use: Hook<InventoryUseGuard>,
  /// Whether a search of a box or a body goes ahead, asked once before a command moves items in or out
  /// of it, however many.
  pub before_search: Hook<InventorySearchGuard>,
  /// Whether an owner's command drops an item, asked once a command before anything moves. Its answer stands over the
  /// game's rule, so it may allow what the rule refuses as well as refuse what it allows.
  pub before_drop: Hook<InventoryDropGuard>,
}

impl Default for InventoryHooks {
  /// Lets every use and every search go ahead, and every drop the game's rule allows.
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
  /// Lists every hook with its kind and whether it holds its default.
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
