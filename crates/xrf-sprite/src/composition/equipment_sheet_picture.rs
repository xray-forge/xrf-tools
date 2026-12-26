use serde::Serialize;
use xrf_math::Rect;

use crate::composition::{EquipmentSheetSlot, SheetSlotContent};

/// Record of what one slot of a composed sheet shows.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetPicture {
  pub cells: Rect<u32>,
  /// Sections of every item in the slot, in config order.
  pub sections: Vec<String>,
  pub content: SheetSlotContent,
}

impl EquipmentSheetPicture {
  /// Returns whether `slot` has the same items and the same picked one, if any.
  ///
  /// Composing the slot again then makes the same picture, unless the items themselves are drawn differently.
  pub fn is_composed_as(&self, slot: &EquipmentSheetSlot<'_>) -> bool {
    self.content.find_picked() == slot.picked.map(|item| item.section.as_str())
      && self.sections.iter().eq(slot.items.iter().map(|item| &item.section))
  }
}
