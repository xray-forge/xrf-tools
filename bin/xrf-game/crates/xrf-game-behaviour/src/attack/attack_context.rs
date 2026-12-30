use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_contract::{CreatureRequests, DamageTypes, Hit};
use xrf_game_inventory::Inventory;
use xrf_game_objects::{EntityName, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::attack::attack_order::AttackOrder;
use crate::monster::attack_bodies::AttackBodies;
use crate::monster::creature_attack_definition::CreatureAttackDefinition;

/// Input and output of an attack step.
pub struct AttackContext<'a> {
  /// Body attacks of creatures by entity; a creature without one attacks with a firearm.
  pub definitions: &'a BTreeMap<EntityName, Arc<CreatureAttackDefinition>>,
  /// Damage types of the game, one of which each strike names.
  pub damage_types: &'a DamageTypes,
  /// Orders of the attackers, removed when they end.
  pub orders: &'a mut Store<AttackOrder, Online>,
  /// Life, position and firearm rounds of every object.
  pub objects: &'a ObjectRegistry,
  /// Items that creatures hold.
  pub inventory: Inventory<'a>,
  /// Movement and possible leaps of the attackers' bodies.
  pub bodies: &'a dyn AttackBodies,
  pub requests: &'a mut Store<CreatureRequests, Online>,
  /// Receives the hits that monsters land with their bodies.
  pub strikes: &'a mut Vec<Hit>,
}
