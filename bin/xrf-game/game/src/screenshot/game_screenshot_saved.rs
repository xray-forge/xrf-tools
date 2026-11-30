use std::path::PathBuf;

use serde::Serialize;
use serde_json::Value;

/// A screenshot written: where, its picture's size, the file's size and the metadata it carries, as the bridge's
/// capture answers it by the readings' rules and the console says it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameScreenshotSaved {
  /// The file written.
  pub path: PathBuf,
  /// The picture's width, in pixels.
  pub width_px: u32,
  /// The picture's height, in pixels.
  pub height_px: u32,
  /// The file's size.
  pub size_bytes: u64,
  /// What it shows and where the game stood, as its text chunk holds it.
  pub metadata: Value,
}

impl GameScreenshotSaved {
  /// What the console answers it with: the file's name first, as a toast shows it, then its folder and sizes.
  pub(crate) fn describe(&self) -> Vec<String> {
    let name: String = self
      .path
      .file_name()
      .map(|name| name.to_string_lossy().into_owned())
      .unwrap_or_default();
    let folder: String = self
      .path
      .parent()
      .map(|folder| folder.display().to_string())
      .unwrap_or_default();

    vec![
      format!("Screenshot saved: {name}"),
      format!(
        "In {folder}: {} x {} px, {} bytes",
        self.width_px, self.height_px, self.size_bytes
      ),
    ]
  }
}
