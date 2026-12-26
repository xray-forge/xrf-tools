use std::path::Path;

use serde::{Serialize, Serializer};
#[cfg(feature = "typescript-bindings")]
use xrf_archive::ArchiveFileDescriptor;
use xrf_archive::{ArchiveDescriptor, ArchiveProject};
#[cfg(feature = "typescript-bindings")]
use xrf_collections::HashMap;

/// Serialized view of an [`ArchiveProject`], a volume set merged into a single name table. It borrows the project, so
/// sending the subject copies none of its rows.
///
/// Entries merge by their registered path, so one authored name under two entry points stays two entries
/// ([`ArchiveDescriptor::join_entry_name`]).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Serialize)]
#[serde(rename = "ArchiveProject", rename_all = "camelCase")]
pub(crate) struct ArchiveProjectView<'a> {
  /// Volumes in merge order. The later one wins, so searching them as separate sources needs the reverse order.
  archives: &'a [ArchiveDescriptor],
  /// Entries by their name within the project.
  #[serde(serialize_with = "ArchiveProjectView::serialize_files")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = HashMap<String, ArchiveFileDescriptor>))]
  files: &'a ArchiveProject,
  /// Entries that a later volume overwrote in the merge, in the order they were displaced.
  #[serde(serialize_with = "ArchiveProjectView::serialize_shadowed")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<ArchiveFileDescriptor>))]
  shadowed: &'a ArchiveProject,
  /// Path of the only volume when one file was read, or the common parent directory of the volumes. Mounting it reaches
  /// exactly the entries of this project.
  root: &'a Path,
  /// Total size of the merged entries unpacked, in bytes.
  size_real: u64,
}

impl ArchiveProjectView<'_> {
  /// Serializes `project` as its view, for a field that holds the project.
  pub(crate) fn serialize_project<S: Serializer>(project: &ArchiveProject, serializer: S) -> Result<S::Ok, S::Error> {
    ArchiveProjectView::from(project).serialize(serializer)
  }

  /// Serializes the name table as a map from each name to its winning row.
  fn serialize_files<S: Serializer>(project: &&ArchiveProject, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(project.list_files().map(|file| (&file.name, file)))
  }

  fn serialize_shadowed<S: Serializer>(project: &&ArchiveProject, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(project.list_shadowed())
  }
}

impl<'a> From<&'a ArchiveProject> for ArchiveProjectView<'a> {
  fn from(project: &'a ArchiveProject) -> Self {
    Self {
      archives: project.list_archives(),
      files: project,
      shadowed: project,
      root: project.get_root(),
      size_real: project.get_real_size(),
    }
  }
}
