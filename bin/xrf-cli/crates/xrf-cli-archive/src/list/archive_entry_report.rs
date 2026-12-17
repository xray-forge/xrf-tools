use serde::Serialize;
use xrf_archive::{ArchiveEntryCoding, ArchiveFileDescriptor, ArchiveProject};

use crate::list::archive_shared_payload_index::ArchiveSharedPayloadIndex;

/// One name-table entry, as a machine reads it.
///
/// `name` stays as the name table authored it, `\`-separated: that is an engine identity rather than
/// a host path. `source` is a portable display string, because serializing a `PathBuf` fails outright
/// on a host name that is not valid Unicode and a report describes a run rather than addressing one.
///
/// Lives here rather than beside `find` because listing is the command whose whole answer is entries;
/// `find` reports the same shape, as it already borrows this command's selection rules.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveEntryReport {
  /// How the payload is stored, raw for a directory, which has none.
  coding: ArchiveEntryCoding,
  is_directory: bool,
  name: String,
  /// Other entries a reader locates at the same stored bytes, by authored name.
  ///
  /// Derived from equal volume, offset, sizes and checksum rather than recorded by whatever packed the set: the format
  /// keeps no alias field, so this says what reads alike and never which entry was written first. Empty for an entry
  /// with a payload of its own.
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
      // An entry names its volume by position, so the set it belongs to is what turns that back into a path a reader
      // of the report can act on. An entry whose volume the project does not hold reports no source rather than
      // failing a listing over a diagnostic field.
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
