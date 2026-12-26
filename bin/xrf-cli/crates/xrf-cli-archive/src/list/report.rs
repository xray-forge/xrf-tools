use serde::Serialize;
use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};

use crate::list::archive_entry_report::ArchiveEntryReport;
use crate::list::archive_shared_payload_index::ArchiveSharedPayloadIndex;

/// Report of `archive list`, with every selected entry regardless of verbosity.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveListReport {
  entries: Vec<ArchiveEntryReport>,
}

impl ArchiveListReport {
  pub(crate) fn new(
    project: &ArchiveProject,
    entries: &[&ArchiveFileDescriptor],
    shared: &ArchiveSharedPayloadIndex<'_>,
  ) -> Self {
    Self {
      entries: ArchiveEntryReport::list(project, entries, shared),
    }
  }
}
