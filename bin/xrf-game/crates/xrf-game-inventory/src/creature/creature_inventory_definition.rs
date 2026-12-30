use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionReferenceMap};

use crate::creature::creature_inventory_kind::CreatureInventoryKind;
use crate::slot::slot_kind::SlotKind;

/// Inventory of a creature: how much it carries and where it keeps it. Others may search the body of a dead creature
/// that has one. xray16: `CInventoryOwner`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = CreatureInventoryKind)]
pub struct CreatureInventoryDefinition {
  /// Weight it carries, before what its gear adds.
  #[field(min = 0, unit = "kilograms")]
  pub max_weight: f32,
  /// Whether it refuses an item that would take it over its weight. Otherwise it takes the item, and the load tires it.
  #[field(default = true)]
  pub is_weight_limited: bool,
  /// Whether it may hang items on a belt, which its outfit gives room for.
  #[field(default = false)]
  pub has_belt: bool,
  /// Whether an item that goes to a slot is taken in hand, when the hand is empty.
  #[field(default = false)]
  pub is_auto_wield: bool,
  /// Slots that take no item, numbered as an item's `slot`.
  pub refused_slots: Vec<u8>,
  /// Places in each slot it has: `slots.outfit = 1`. One of 0 has places only while a worn item gives it some, and it
  /// has no slot that is left out.
  pub slots: DefinitionReferenceMap<SlotKind, u32>,
}
