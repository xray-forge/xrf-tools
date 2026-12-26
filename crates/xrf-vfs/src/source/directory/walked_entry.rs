use std::path::PathBuf;

/// File or directory found on a walk, by its path relative to the tree's root.
#[derive(Debug)]
pub(crate) enum WalkedEntry {
  File(PathBuf),
  Directory(PathBuf),
}
