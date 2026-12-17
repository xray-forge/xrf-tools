use std::path::Path;

use serde::Serialize;
use xrf_sprite::{EquipmentSheet, EquipmentSheetPicture};

/// The sheet `icon render-sheet` wrote, and where what each of its slots shows came from.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IconRenderSheetReport {
  destination: String,
  width: u32,
  height: u32,
  /// Pixels a cell spans on it.
  density: u32,
  slots: Vec<EquipmentSheetPicture>,
}

impl IconRenderSheetReport {
  pub(crate) fn new(destination: &Path, density: u32, sheet: EquipmentSheet) -> Self {
    Self {
      destination: xrf_fs::format_portable_path(destination),
      width: sheet.ground.width(),
      height: sheet.ground.height(),
      density,
      slots: sheet.entries.into_iter().map(|entry| entry.picture).collect(),
    }
  }
}
