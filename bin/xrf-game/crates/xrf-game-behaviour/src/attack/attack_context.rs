use xrf_game_contract::{CreatureRequests, Hit};
use xrf_game_inventory::Inventory;
use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Store};

use crate::attack::attack_order::AttackOrder;
use crate::monster::attack_bodies::AttackBodies;
use crate::monster::monster_attack_configs::MonsterAttackConfigs;

/// Per-step attack context.
pub struct AttackContext<'a> {
  /// How monsters strike and leap.
  pub monsters: &'a MonsterAttackConfigs,
  /// The orders the attackers follow, which the controller ends.
  pub orders: &'a mut Store<AttackOrder, Online>,
  /// Read for who lives, where they stand and the rounds in their firearms.
  pub objects: &'a ObjectRegistry,
  /// Read for what each holds in hand.
  pub inventory: Inventory<'a>,
  /// The attackers' bodies, asked how they go and may leap.
  pub bodies: &'a dyn AttackBodies,
  pub requests: &'a mut Store<CreatureRequests, Online>,
  /// Where the hits monsters land with their bodies go.
  pub strikes: &'a mut Vec<Hit>,
}
