use std::path::{Path, PathBuf};

use xrf_job::parallel::prelude::*;

use crate::source::directory::{WalkedDirectory, WalkedEntry};

/// Files at and below one directory of a loose tree, in relative-path order, and the commit journals found with them.
///
/// Paths compare component by component, so walking entries by name yields that order without a sort.
#[derive(Debug, Default)]
pub(crate) struct WalkedTree {
  pub(crate) files: Vec<PathBuf>,
  pub(crate) journals: Vec<PathBuf>,
  /// Whether a directory could not be read whole, so files may be missing.
  pub(crate) is_partial: bool,
}

impl WalkedTree {
  /// Reads the tree at `relative` below `root` on this thread.
  pub(crate) fn read(root: &Path, relative: &Path) -> Self {
    let walked: WalkedDirectory = WalkedDirectory::read(root, relative);
    let below: Vec<Self> = walked
      .list_directories()
      .into_iter()
      .map(|directory| Self::read(root, directory))
      .collect();

    Self::join(walked, below)
  }

  /// Reads the same tree with sibling directories in parallel on the caller's pool.
  pub(crate) fn read_parallel(root: &Path, relative: &Path) -> Self {
    let walked: WalkedDirectory = WalkedDirectory::read(root, relative);
    let below: Vec<Self> = walked
      .list_directories()
      .into_par_iter()
      .map(|directory| Self::read_parallel(root, directory))
      .collect();

    Self::join(walked, below)
  }

  /// Joins a directory's own files with the trees `below` it, one per subdirectory in order.
  fn join(walked: WalkedDirectory, below: Vec<Self>) -> Self {
    let mut below = below.into_iter();
    let mut tree: Self = Self {
      files: Vec::new(),
      journals: walked.journals,
      is_partial: walked.is_partial,
    };

    for entry in walked.entries {
      match entry {
        WalkedEntry::File(path) => tree.files.push(path),
        WalkedEntry::Directory(_) => {
          let Self {
            files,
            journals,
            is_partial,
          } = below.next().unwrap_or_default();

          tree.files.extend(files);
          tree.journals.extend(journals);
          tree.is_partial |= is_partial;
        }
      }
    }

    tree
  }
}
