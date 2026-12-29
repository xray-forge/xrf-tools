use serde::Serialize;
use xrf_game_definition::Definition;

use crate::creature::creature_inventory_kind::CreatureInventoryKind;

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
  /// Whether its outfit, its backpack and the artefacts on its belt all add their `carry_weight`. Otherwise only an
  /// outfit adds weight, its `npc_carry_weight`.
  #[field(default = false)]
  pub has_gear_bonus: bool,
  /// Whether an item that goes to a slot is taken in hand, when the hand is empty.
  #[field(default = false)]
  pub is_auto_wield: bool,
  /// Slots that take no item, numbered as an item's `slot`.
  pub refused_slots: Vec<u8>,
}
