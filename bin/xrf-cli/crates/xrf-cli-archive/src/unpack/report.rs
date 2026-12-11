//! What an `archive unpack --dry-run` run reports to a machine.
//!
//! A completed run reports `xrf_archive_pack::ArchiveUnpackResult` directly: it is already this workspace's
//! shape for what unpacking produced, shared with the editor over IPC, and a second CLI-only
//! shape for the same operation is the drift the reporting contract exists to remove. Both branches
//! render their paths through `xrf_fs::format_path`, so `destination` means one thing either way.
//!
//! A dry run produced no such result, so what it reports is what it would have written: the same
//! summary it printed, saying plainly that nothing was.

use serde::Serialize;
use xrf_archive::ArchiveProject;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveUnpackDryReport {
  archives: usize,
  destination: String,
  /// Directory records, which a run creates as folders rather than writes as files.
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
