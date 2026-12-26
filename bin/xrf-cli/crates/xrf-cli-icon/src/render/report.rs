use std::path::Path;

use serde::Serialize;

/// Report of `icon render`: the drawn icon and its file.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IconRenderReport {
  destination: String,
  height: u32,
  source: String,
  width: u32,
}

impl IconRenderReport {
  pub(crate) fn new(source: &Path, destination: &Path, (width, height): (u32, u32)) -> Self {
    Self {
      destination: xrf_fs::format_portable_path(destination),
      height,
      source: xrf_fs::format_portable_path(source),
      width,
    }
  }
}
