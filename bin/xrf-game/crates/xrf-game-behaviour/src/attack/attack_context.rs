use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_contract::{CreatureRequests, Hit};
use xrf_game_inventory::Inventory;
use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Store};

use crate::attack::attack_order::AttackOrder;
use crate::monster::attack_bodies::AttackBodies;
use crate::monster::creature_attack_definition::CreatureAttackDefinition;

/// Per-step attack context.
pub struct AttackContext<'a> {
  /// How creatures attack with their bodies, by section.
  pub definitions: &'a BTreeMap<String, Arc<CreatureAttackDefinition>>,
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
