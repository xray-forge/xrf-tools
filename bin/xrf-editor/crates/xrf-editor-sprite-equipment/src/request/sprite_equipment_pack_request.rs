use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Request to pack loose icons into an equipment sheet.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentPackRequest {
  /// Directory of the loose icons.
  pub source_path: PathBuf,
  /// Path of the sheet to write.
  pub output_path: PathBuf,
  /// Path of the `system.ltx` that declares the icons and their places.
  pub system_ltx_path: PathBuf,
  /// Whether to resolve the config with the DLTX patch dialect.
  pub is_dltx: bool,
}
