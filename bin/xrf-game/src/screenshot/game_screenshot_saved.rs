use std::path::PathBuf;

use serde::Serialize;
use serde_json::Value;

/// Written screenshot: path, picture size, file size and metadata, as bridge captures and the console report it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameScreenshotSaved {
  /// Written file.
  pub path: PathBuf,
  /// Picture width in pixels.
  pub width_px: u32,
  /// Picture height in pixels.
  pub height_px: u32,
  /// File size.
  pub size_bytes: u64,
  /// Metadata from the file text chunk.
  pub metadata: Value,
}

impl GameScreenshotSaved {
  /// Returns the console lines: the file name first, as a toast shows it, then directory and sizes.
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
