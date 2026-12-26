use serde::Serialize;
use xrf_archive::{ArchiveEntryCoding, ArchiveFileDescriptor, ArchiveProject};

use crate::list::archive_shared_payload_index::ArchiveSharedPayloadIndex;

/// One name-table entry in a report.
///
/// `name` is the `\`-separated engine name as authored. `source` is the volume's path as a portable display string,
/// because serializing a `PathBuf` fails on a name that is not valid Unicode.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveEntryReport {
  /// Storage of the payload; raw for a directory, which has none.
  coding: ArchiveEntryCoding,
  is_directory: bool,
  name: String,
  /// Names of other entries located at the same stored bytes, empty when the payload is not shared.
  ///
  /// Found by equal volume, offset, sizes and checksum, because the format keeps no alias field. They do not say which
  /// entry was written first.
  shared_with: Vec<String>,
  size_compressed: u64,
  size_real: u64,
  source: String,
}

impl ArchiveEntryReport {
  pub(crate) fn new(
    project: &ArchiveProject,
    entry: &ArchiveFileDescriptor,
    shared: &ArchiveSharedPayloadIndex<'_>,
  ) -> Self {
    Self {
      coding: entry.coding,
      is_directory: entry.is_directory,
      name: entry.name.to_string(),
      shared_with: shared.list_others_of(entry),
      size_compressed: entry.size_compressed,
      size_real: entry.size_real,
      // An entry holds its volume by position, so the path comes from the project. A volume the project does not hold
      // leaves the path empty rather than failing the listing.
      source: project
        .get_volume_of(entry)
        .map(|volume| xrf_fs::format_portable_path(&volume.path))
        .unwrap_or_default(),
    }
  }

  pub(crate) fn list(
    project: &ArchiveProject,
    entries: &[&ArchiveFileDescriptor],
    shared: &ArchiveSharedPayloadIndex<'_>,
  ) -> Vec<Self> {
    entries.iter().map(|entry| Self::new(project, entry, shared)).collect()
  }
}
