/// Rule that kept a file out of the archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchivePackSkipReason {
  /// Matched a configured `exclude_exts` pattern.
  ExcludedExtension,
  /// Matched the built-in list of editor and source leftovers.
  SkipList,
  /// Left by a staged write that never finished, such as a killed unpack.
  UnfinishedWrite,
}

impl ArchivePackSkipReason {
  /// Returns the words a printed line gives for the reason.
  pub const fn as_label(self) -> &'static str {
    match self {
      Self::ExcludedExtension => "excluded extension",
      Self::SkipList => "skip list",
      Self::UnfinishedWrite => "unfinished write",
    }
  }
}
