use std::path::PathBuf;

/// Entries of one volume registered outside the gamedata directory, which no lookup reaches.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XrayOutsideEntries {
  /// Volume file holding the entries.
  pub volume: PathBuf,
  /// Number of files registered outside, including ones a later volume replaced.
  pub count: usize,
  /// Sorted unique first components of their paths relative to `$fs_root$`, such as `levels` or `bin`.
  pub directories: Vec<String>,
}
