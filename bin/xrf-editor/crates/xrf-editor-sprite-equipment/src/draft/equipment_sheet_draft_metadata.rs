use serde::Serialize;
use xrf_editor_core::content::ContentId;
use xrf_editor_core::session::SessionId;
use xrf_sprite::{EquipmentSheetSize, EquipmentSlotEdits};

use crate::draft::EquipmentDraftEntry;

/// Everything the editor is told about one draft.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetDraftMetadata {
  /// The open sheet it was made for.
  pub sheet_id: SessionId,
  /// Pixels a grid cell spans on it.
  pub density: u32,
  /// Pixels a grid cell spans as the configuration declares it: where `density` is another, the configuration has to
  /// change with the sheet.
  pub cell_size: u32,
  pub width: u32,
  pub height: u32,
  /// What to ask the image lying under every slot by, as large as the sheet.
  pub ground_id: ContentId,
  /// Every slot, from the lowest to the topmost where they lie over each other.
  pub entries: Vec<EquipmentDraftEntry>,
  /// Where its items lie, which each shared slot shows and its cells, as it was drawn.
  pub edits: EquipmentSlotEdits,
}

impl EquipmentSheetDraftMetadata {
  /// Its whole cells.
  pub fn get_size(&self) -> EquipmentSheetSize {
    EquipmentSheetSize::of_pixels(self.width, self.height, self.density)
  }
}
