use serde::Serialize;
use xrf_math::Rect;

use crate::composition::{EquipmentSheetSlot, SheetSlotContent};

/// What became of one slot of a composed sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetPicture {
  pub cells: Rect<u32>,
  /// Every item in the slot, in the order the configs declare them.
  pub sections: Vec<String>,
  pub content: SheetSlotContent,
}

impl EquipmentSheetPicture {
  /// Whether it is what `slot` would be given: the slot has the same items, and the same one of them picked or none.
  /// Where the items are drawn alike too, composing the slot again would make the same picture.
  pub fn is_composed_as(&self, slot: &EquipmentSheetSlot<'_>) -> bool {
    self.content.find_picked() == slot.picked.map(|item| item.section.as_str())
      && self.sections.iter().eq(slot.items.iter().map(|item| &item.section))
  }
}
