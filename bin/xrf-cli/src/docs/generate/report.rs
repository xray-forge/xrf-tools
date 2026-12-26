use std::path::Path;

use serde::Serialize;

/// Report of `docs generate`, in either mode.
///
/// A check lists the drift it found in `stale`, and a write lists the pages it deleted in `removed`; the other list is
/// empty. `isCheck` tells the modes apart in a saved report.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocsGenerateReport {
  directory: String,
  is_check: bool,
  pages: usize,
  removed: Vec<String>,
  stale: Vec<String>,
}

impl DocsGenerateReport {
  /// Creates the report of a `--check` run.
  ///
  /// Each entry of `stale` is a line the check printed: `missing:`, `outdated:` or `unexpected:`, then the page name.
  pub(crate) fn checked(directory: &Path, pages: usize, stale: Vec<String>) -> Self {
    Self {
      directory: xrf_fs::format_portable_path(directory),
      is_check: true,
      pages,
      removed: Vec::new(),
      stale,
    }
  }

  /// Creates the report of a writing run; `removed` lists the pages it deleted, such as those of a renamed group.
  pub(crate) fn written(directory: &Path, pages: usize, removed: Vec<String>) -> Self {
    Self {
      directory: xrf_fs::format_portable_path(directory),
      is_check: false,
      pages,
      removed,
      stale: Vec::new(),
    }
  }
}
