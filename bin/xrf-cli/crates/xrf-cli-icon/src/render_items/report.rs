use std::path::Path;

use serde::Serialize;

use crate::render_items::skipped_item::SkippedItem;

/// Report of `icon render-items`: the drawn and the skipped items.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IconRenderItemsReport {
  destination: String,
  /// Drawn sections, each written to the file of its name.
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
