use serde::Serialize;
use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};

use crate::list::archive_entry_report::ArchiveEntryReport;
use crate::list::archive_shared_payload_index::ArchiveSharedPayloadIndex;

/// What `archive find` matched.
///
/// Matches carry the same entry shape a listing reports, since this command narrows a listing rather
/// than answering a different question. The query is echoed back so a stored result says what
/// produced it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveFindReport {
  entries: Vec<ArchiveEntryReport>,
  query: String,
}

impl ArchiveFindReport {
  pub(crate) fn new(
    project: &ArchiveProject,
    query: &str,
    entries: &[&ArchiveFileDescriptor],
    shared: &ArchiveSharedPayloadIndex<'_>,
  ) -> Self {
    Self {
      entries: ArchiveEntryReport::list(project, entries, shared),
      query: String::from(query),
    }
  }
}
