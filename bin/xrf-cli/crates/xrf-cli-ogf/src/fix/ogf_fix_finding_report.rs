use std::path::Path;

use serde::Serialize;

/// Visual that `xray-ogf fix` could not fix: unreadable, refused by the reader, or not written.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OgfFixFindingReport {
  message: String,
  source: String,
}

impl OgfFixFindingReport {
  pub(crate) fn new(source: &Path, message: String) -> Self {
    Self {
      message,
      source: xrf_fs::format_portable_path(source),
    }
  }
}
