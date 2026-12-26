use crate::pack::source::ArchivePackSkipReason;

/// One file the rules left out, by its archive name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchivePackSkippedFile {
  pub name: String,
  pub reason: ArchivePackSkipReason,
}
