//! Report of `archive unpack --dry-run`: what the run would have written.
//!
//! A completed run reports `xrf_archive_pack::ArchiveUnpackResult` instead, the shape shared with the editor.

use serde::Serialize;
use xrf_archive::ArchiveProject;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveUnpackDryReport {
  archives: usize,
  destination: String,
  /// Directory records, which a run creates rather than writes as files.
  directories: usize,
  files: usize,
  is_dry_run: bool,
  size_compressed: u64,
  size_real: u64,
  source: String,
}

impl ArchiveUnpackDryReport {
  pub(crate) fn new(project: &ArchiveProject, source: &str, destination: &str) -> Self {
    Self {
      archives: project.list_archives().len(),
      destination: String::from(destination),
      directories: project.count_directories(),
      files: project.count_files(),
      is_dry_run: true,
      size_compressed: project.sum_compressed_size(),
      size_real: project.get_real_size(),
      source: String::from(source),
    }
  }
}
