use std::path::PathBuf;

use serde::Serialize;
use serde_json::Value;

/// Written screenshot, as the bridge and the console report it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameScreenshotSaved {
  /// Path of the file.
  pub path: PathBuf,
  /// Width of the picture in pixels.
  pub width_px: u32,
  /// Height of the picture in pixels.
  pub height_px: u32,
  /// Size of the file in bytes.
  pub size_bytes: u64,
  /// Metadata from the file's text chunk.
  pub metadata: Value,
}

impl GameScreenshotSaved {
  /// Returns the console lines: the file name, which a toast shows, then the directory and sizes.
  pub(crate) fn describe(&self) -> Vec<String> {
    let name: String = self
      .path
      .file_name()
      .map(|name| name.to_string_lossy().into_owned())
      .unwrap_or_default();
    let directory: String = self
      .path
      .parent()
      .map(|directory| directory.display().to_string())
      .unwrap_or_default();

    vec![
      format!("Screenshot saved: {name}"),
      format!(
        "In {directory}: {} x {} px, {} bytes",
        self.width_px, self.height_px, self.size_bytes
      ),
    ]
  }
}
