use serde::Serialize;
use xrf_archive::ArchiveProject;

use crate::info::archive_volume_report::ArchiveVolumeReport;

/// Report of `archive info`, with every volume regardless of verbosity.
///
/// Paths are portable display strings, because serializing a `PathBuf` fails on a name that is not valid Unicode.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveInfoReport {
  directories: usize,
  files: usize,
  root: String,
  size_compressed: u64,
  size_real: u64,
  volumes: Vec<ArchiveVolumeReport>,
}

impl ArchiveInfoReport {
  pub(crate) fn new(project: &ArchiveProject) -> Self {
    Self {
      directories: project.count_directories(),
      files: project.count_files(),
      root: xrf_fs::format_portable_path(project.get_root()),
      size_compressed: project.sum_compressed_size(),
      size_real: project.get_real_size(),
      volumes: project.list_archives().iter().map(ArchiveVolumeReport::new).collect(),
    }
  }
}
