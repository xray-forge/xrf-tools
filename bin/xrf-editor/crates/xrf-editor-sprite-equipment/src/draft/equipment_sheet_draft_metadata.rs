use serde::Serialize;
use xrf_editor_core::content::ContentId;
use xrf_editor_core::session::SessionId;
use xrf_sprite::{EquipmentSheetSize, EquipmentSlotEdits};

use crate::draft::EquipmentDraftEntry;

/// Description of a draft for the page.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetDraftMetadata {
  /// Open sheet the draft was composed for.
  pub sheet_id: SessionId,
  /// Pixels per grid cell in the draft.
  pub density: u32,
  /// Pixels per grid cell in the configuration. When `density` differs, the configuration must change with the sheet.
  pub cell_size: u32,
  pub width: u32,
  pub height: u32,
  /// Id of the image under every slot, as large as the sheet.
  pub ground_id: ContentId,
  /// Slots from the lowest to the topmost, where they overlap.
  pub entries: Vec<EquipmentDraftEntry>,
  /// Item places, picks and size the draft was composed with.
  pub edits: EquipmentSlotEdits,
}

impl EquipmentSheetDraftMetadata {
  /// Returns the size in whole cells.
  pub fn get_size(&self) -> EquipmentSheetSize {
    EquipmentSheetSize::of_pixels(self.width, self.height, self.density)
  }
}
