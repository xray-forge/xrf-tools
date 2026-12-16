use xrf_game_contract::{CreatureIntent, CreatureRequests};
use xrf_game_inventory::Inventory;
use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Store};

use crate::attack::attack_order::AttackOrder;

/// Per-step attack context: the orders the attackers follow, the object registry, read for who lives, where they stand
/// and the rounds in their firearms, the inventory, read for what each holds in hand, and the creatures' intents and
/// requests, which the controller writes.
pub struct AttackContext<'a> {
  pub orders: &'a Store<AttackOrder, Online>,
  pub objects: &'a ObjectRegistry,
  pub inventory: Inventory<'a>,
  pub intents: &'a mut Store<CreatureIntent, Online>,
  pub requests: &'a mut Store<CreatureRequests, Online>,
}
