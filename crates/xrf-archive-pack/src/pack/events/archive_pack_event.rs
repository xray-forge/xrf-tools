use std::path::Path;

use crate::pack::ArchivePackEntryOutcome;
use crate::pack::config::ArchivePackConfig;
use crate::pack::source::{ArchivePackExcludedDirectory, ArchivePackSkippedFile};

/// One event of a packing run, borrowed from the run and sent as it happens.
#[derive(Clone, Copy, Debug)]
pub enum ArchivePackEvent<'e> {
  /// Settings of the run, sent before any work.
  Settings(&'e ArchivePackConfig),
  /// Selected directories and everything the rules left out, sent before any volume exists.
  ///
  /// `directories` are the rows the archive will hold. The omissions are sorted by name, because the walk finds them in
  /// the host's order.
  Selection {
    directories: &'e [String],
    excluded_directories: &'e [ArchivePackExcludedDirectory],
    skipped_files: &'e [ArchivePackSkippedFile],
  },
  /// Outcome of one entry, with its size as read and as written.
  Entry {
    name: &'e str,
    outcome: ArchivePackEntryOutcome<'e>,
    size_real: u64,
    size_compressed: u64,
  },
  /// A volume about to be created at `path`, replacing any file there. A run that fails inside the volume has already
  /// sent this.
  VolumeOpened { path: &'e Path },
  /// A closed volume of `size` bytes with `entries` files.
  VolumeClosed { path: &'e Path, size: u64, entries: usize },
}
