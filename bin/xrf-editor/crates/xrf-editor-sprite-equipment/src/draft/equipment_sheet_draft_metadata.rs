use serde::Serialize;
use xrf_editor_core::session::SessionId;
use xrf_sprite::EquipmentSheetPicture;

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
  /// What became of each slot, in the order the configuration declares their first items.
  pub pictures: Vec<EquipmentSheetPicture>,
}
