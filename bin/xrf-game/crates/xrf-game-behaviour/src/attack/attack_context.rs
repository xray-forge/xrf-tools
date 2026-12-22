use xrf_game_contract::CreatureRequests;
use xrf_game_inventory::Inventory;
use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Store};

use crate::attack::attack_order::AttackOrder;

/// Per-step attack context: the orders the attackers follow, which the controller ends, the object registry, read for
/// who lives, where they stand and the rounds in their firearms, the inventory, read for what each holds in hand, and
/// the creatures' requests, which the controller writes.
pub struct AttackContext<'a> {
  pub orders: &'a mut Store<AttackOrder, Online>,
  pub objects: &'a ObjectRegistry,
  pub inventory: Inventory<'a>,
  pub requests: &'a mut Store<CreatureRequests, Online>,
}
