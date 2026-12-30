use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionReference};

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
  /// Whether the command that drops what is in hand leaves its item there.
  #[field(default = false)]
  pub is_kept_on_drop: bool,
  /// Part of its item's modifiers that counts for the creature. Without it, the item is carried and not worn.
  pub worn_share: Option<WornShare>,
}
