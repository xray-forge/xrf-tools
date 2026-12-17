use serde::Serialize;
use xrf_math::Rect;

use crate::composition::SheetSlotContent;

/// What became of one slot of a composed sheet.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetPicture {
  pub cells: Rect<u32>,
  /// Every item in the slot, in the order the configs declare them.
  pub sections: Vec<String>,
  pub content: SheetSlotContent,
}
