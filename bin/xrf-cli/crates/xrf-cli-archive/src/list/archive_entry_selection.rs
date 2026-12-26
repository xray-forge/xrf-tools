use clap::ArgMatches;
use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};

/// Name-table records to include in a listing.
#[derive(Clone, Copy)]
pub(crate) enum ArchiveEntrySelection {
  All,
  Files,
  Directories,
}

impl ArchiveEntrySelection {
  /// Returns the selection named by `--files` or `--directories`, or every record without either.
  pub(crate) fn of(matches: &ArgMatches) -> Self {
    if matches.get_flag("files") {
      Self::Files
    } else if matches.get_flag("directories") {
      Self::Directories
    } else {
      Self::All
    }
  }

  /// Returns the selected records of `project`, ordered by name.
  pub(crate) fn select(self, project: &ArchiveProject) -> Vec<&ArchiveFileDescriptor> {
    let mut entries: Vec<&ArchiveFileDescriptor> = project
      .list_files()
      .filter(|entry| match self {
        Self::All => true,
        Self::Files => !entry.is_directory,
        Self::Directories => entry.is_directory,
      })
      .collect();

    entries.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    entries
  }
}
