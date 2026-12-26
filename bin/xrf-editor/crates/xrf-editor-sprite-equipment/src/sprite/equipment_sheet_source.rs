use serde::{Deserialize, Serialize};

/// Source of an equipment sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum EquipmentSheetSource {
  /// Loose `.dds` on disk, by its filesystem path.
  File { path: String },
  /// Sheet of the roots, by its engine reference such as `ui\ui_icon_equipment`.
  Asset { reference: String },
}

impl EquipmentSheetSource {
  /// Returns the path or reference, as the display name.
  pub fn label(&self) -> &str {
    match self {
      Self::File { path } => path,
      Self::Asset { reference } => reference,
    }
  }
}
