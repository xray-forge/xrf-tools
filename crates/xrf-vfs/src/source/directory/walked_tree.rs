use std::path::{Path, PathBuf};

use xrf_job::parallel::prelude::*;

use crate::source::directory::{WalkedDirectory, WalkedEntry};

/// The files at and below one directory of a loose tree, in relative-path order, and the commit journals found beside
/// them.
///
/// A path compares component by component, so taking each directory's entries by name, with a directory's own files in
/// its place, puts the whole tree in order without comparing two paths.
#[derive(Debug, Default)]
pub(crate) struct WalkedTree {
  pub(crate) files: Vec<PathBuf>,
  pub(crate) journals: Vec<PathBuf>,
}

impl WalkedTree {
  /// Reads the tree at `relative` below `root`, one directory at a time on this thread.
  pub(crate) fn read(root: &Path, relative: &Path) -> Self {
    let walked: WalkedDirectory = WalkedDirectory::read(root, relative);
    let below: Vec<Self> = walked
      .list_directories()
      .into_iter()
      .map(|directory| Self::read(root, directory))
      .collect();

    Self::join(walked, below)
  }

  /// Reads the same tree with directories beside each other read in parallel on the caller's pool.
  pub(crate) fn read_parallel(root: &Path, relative: &Path) -> Self {
    let walked: WalkedDirectory = WalkedDirectory::read(root, relative);
    let below: Vec<Self> = walked
      .list_directories()
      .into_par_iter()
      .map(|directory| Self::read_parallel(root, directory))
      .collect();

    Self::join(walked, below)
  }

  /// A directory's own files with the trees `below` it, one for each of its directories in order.
  fn join(walked: WalkedDirectory, below: Vec<Self>) -> Self {
    let mut below = below.into_iter();
    let mut tree: Self = Self {
      files: Vec::new(),
      journals: walked.journals,
    };

    for entry in walked.entries {
      match entry {
        WalkedEntry::File(path) => tree.files.push(path),
        WalkedEntry::Directory(_) => {
          let Self { files, journals } = below.next().unwrap_or_default();

          tree.files.extend(files);
          tree.journals.extend(journals);
        }
      }
    }

    tree
  }
}
