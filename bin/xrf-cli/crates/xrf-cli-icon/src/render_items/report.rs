use std::path::Path;

use serde::Serialize;

use crate::render_items::skipped_item::SkippedItem;

/// What `icon render-items` drew into its directory, and what it could not.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IconRenderItemsReport {
  destination: String,
  /// The sections drawn, each into the file of its name.
  rendered: Vec<String>,
  skipped: Vec<SkippedItem>,
}

impl IconRenderItemsReport {
  pub(crate) fn new(destination: &Path, rendered: Vec<String>, skipped: Vec<SkippedItem>) -> Self {
    Self {
      destination: xrf_fs::format_portable_path(destination),
      rendered,
      skipped,
    }
  }
}
