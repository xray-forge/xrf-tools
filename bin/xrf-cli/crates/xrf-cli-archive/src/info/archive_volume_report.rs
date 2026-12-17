use serde::Serialize;
use xrf_archive::{ArchiveDescriptor, ArchiveVolumeFormat};

/// One volume of a set.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveVolumeReport {
  entries: usize,
  format: ArchiveVolumeFormat,
  path: String,
  root: String,
  size_compressed: u64,
  size_real: u64,
}

impl ArchiveVolumeReport {
  pub(crate) fn new(archive: &ArchiveDescriptor) -> Self {
    Self {
      entries: archive.entries,
      format: archive.format,
      path: xrf_fs::format_portable_path(&archive.path),
      root: xrf_fs::format_portable_path(&archive.output_root_path),
      size_compressed: archive.get_compressed_size(),
      size_real: archive.get_real_size(),
    }
  }
}
