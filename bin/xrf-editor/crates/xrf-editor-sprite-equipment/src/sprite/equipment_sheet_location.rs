use std::path::PathBuf;

use serde::Serialize;
use xrf_vfs::XrayAsset;

/// Location of an opened sheet and its write target.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetLocation {
  /// Asset found in the roots, or `None` for a file opened by its path.
  pub asset: Option<XrayAsset>,
  /// Absolute path of the sheet, or `None` inside an archive.
  pub path: Option<String>,
  /// Path a write to the sheet lands at, or `None` when it cannot be written.
  pub write_target: Option<String>,
}

impl EquipmentSheetLocation {
  /// Locates a sheet opened by its path, which is also its write target.
  pub fn of_file(path: &str) -> Self {
    Self {
      asset: None,
      path: Some(path.into()),
      write_target: Some(path.into()),
    }
  }

  /// Locates a sheet found in the roots.
  pub fn of_asset(asset: XrayAsset) -> Self {
    Self {
      path: Self::format_display_path(asset.to_physical_path()),
      write_target: Self::format_display_path(asset.to_writable_path().ok()),
      asset: Some(asset),
    }
  }

  /// Formats a path as the editor displays it.
  fn format_display_path(path: Option<PathBuf>) -> Option<String> {
    path.map(|path| path.display().to_string())
  }
}
