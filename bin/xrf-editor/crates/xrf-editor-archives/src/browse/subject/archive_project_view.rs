use std::path::Path;

use serde::{Serialize, Serializer};
#[cfg(feature = "typescript-bindings")]
use xrf_archive::ArchiveFileDescriptor;
use xrf_archive::{ArchiveDescriptor, ArchiveProject};
#[cfg(feature = "typescript-bindings")]
use xrf_collections::HashMap;

/// One volume set at a caller-given path, merged into a single name table. Entries merge by their registered path, so
/// the same authored name under two entry points stays two entries ([`ArchiveDescriptor::join_entry_name`]).
///
/// The page's view of an [`ArchiveProject`], borrowed from it, so sending the subject copies none of its rows.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Serialize)]
#[serde(rename = "ArchiveProject", rename_all = "camelCase")]
pub(crate) struct ArchiveProjectView<'a> {
  /// Volumes in merge order: a later one wins the name table, so a caller searching them as separate sources must
  /// search them in reverse to resolve an entry to the bytes this project's table names.
  archives: &'a [ArchiveDescriptor],
  /// Entries keyed by their name within the project, which is the same allocation each descriptor carries as its
  /// `name`.
  #[serde(serialize_with = "ArchiveProjectView::serialize_files")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = HashMap<String, ArchiveFileDescriptor>))]
  files: &'a ArchiveProject,
  /// Entries a later volume overwrote in the merge, in the order they were displaced.
  #[serde(serialize_with = "ArchiveProjectView::serialize_shadowed")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<ArchiveFileDescriptor>))]
  shadowed: &'a ArchiveProject,
  /// The tightest path holding exactly these volumes: the volume itself when one file was read, the volumes' common
  /// parent when a directory was walked. Mounting it reaches this project's entries and no others, which is what a
  /// caller reading an entry's bytes back out of the filesystem needs.
  root: &'a Path,
  /// Bytes the merged name table's entries occupy once unpacked, summed when the set was read.
  size_real: u64,
}

impl ArchiveProjectView<'_> {
  /// Writes `project` as its view, for a field holding the project itself.
  pub(crate) fn serialize_project<S: Serializer>(project: &ArchiveProject, serializer: S) -> Result<S::Ok, S::Error> {
    ArchiveProjectView::from(project).serialize(serializer)
  }

  /// The name table as a map from each name to the row it answers with.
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
