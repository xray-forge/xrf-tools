use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::item::item_definition::ItemDefinition;
use crate::slot::equip_type_kind::EquipTypeKind;
use crate::slot::slot_kind::SlotKind;
use crate::slot::worn_share::WornShare;

/// Slot: a place for items on a creature, and what an item in it does. A creature inventory says which slots the
/// creature has and how many places are in each.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
#[definition(kind = SlotKind)]
pub struct SlotDefinition {
  /// Place among the slots: a taken item fills the first that has room, and lists show them by it. Slots of one place
  /// go by name.
  pub order: u32,
  /// Equip types of the items that may be moved into it.
  pub takes: Vec<DefinitionReference<EquipTypeKind>>,
  /// Equip types of the items that go into it when taken, each among those it takes. Others go to the pack.
  pub fills_from: Vec<DefinitionReference<EquipTypeKind>>,
  /// Whether its item can be taken in hand.
  #[field(default = false)]
  pub is_drawn: bool,
  /// Action of the controls that takes its item in hand or puts it away, such as `wpn_1`, for a drawn slot. Without it,
  /// no key does.
  pub input_action: Option<String>,
  /// Whether the command that drops what is in hand leaves its item there.
  #[field(default = false)]
  pub is_kept_on_drop: bool,
  /// Whether the next item in the pack moves up when its owner lets go of one: another of the same entity, else the
  /// first that fills the slot.
  #[field(default = false)]
  pub is_refilled: bool,
  /// Part of its item's modifiers that counts for the creature. Without it, the item is carried and not worn.
  pub worn_share: Option<WornShare>,
}

impl SlotDefinition {
  /// Returns whether `item` fits the slot.
  pub(crate) fn is_taking(&self, item: &ItemDefinition) -> bool {
    item
      .equip_types
      .iter()
      .any(|equip_type| self.takes.contains(equip_type))
  }

  /// Returns whether `item` goes into the slot when taken.
  pub(crate) fn is_filled_by(&self, item: &ItemDefinition) -> bool {
    item
      .equip_types
      .iter()
      .any(|equip_type| self.fills_from.contains(equip_type))
  }
}
