use std::path::PathBuf;

/// A file or a directory met on a walk, by its path relative to the tree's root.
#[derive(Debug)]
pub(crate) enum WalkedEntry {
  File(PathBuf),
  Directory(PathBuf),
}
