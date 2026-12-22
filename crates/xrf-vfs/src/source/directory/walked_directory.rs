use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use xrf_fs::{DirEntry, FileType, StagedFile, format_path};

use crate::change::XrayDiskJournal;
use crate::source::directory::WalkedEntry;

/// What one directory of a loose tree holds, read without entering the directories below it, every path relative to the
/// tree's root. Directory links, a repository's `.git` and hidden staging siblings (`.<name>.xrf-…`) are left out, so
/// neither what git stores nor a directory a writer stages a whole tree in is ever entered.
#[derive(Debug, Default)]
pub(crate) struct WalkedDirectory {
  /// Its files and directories, in name order.
  pub(crate) entries: Vec<WalkedEntry>,
  /// The journals of commits under way or cut short.
  pub(crate) journals: Vec<PathBuf>,
}

impl WalkedDirectory {
  /// What git keeps a repository in: a directory, or a file naming one in a worktree. The engine registers neither, as
  /// it skips what is hidden and git hides this on Windows, while `glob` passes a dot name over elsewhere.
  pub(crate) const GIT_NAME: &'static str = ".git";

  /// Reads the directory at `relative` below `root`; what cannot be read is warned about and skipped.
  pub(crate) fn read(root: &Path, relative: &Path) -> Self {
    let mut walked: Self = Self::default();
    let mut named: Vec<(OsString, bool)> = Vec::new();

    match xrf_fs::read_dir(root.join(relative)) {
      Ok(entries) => {
        for entry in entries {
          if let Err(error) = entry.and_then(|entry| walked.take(relative, &entry, &mut named)) {
            Self::warn_unreadable(root, relative, &error);
          }
        }
      }
      Err(error) => Self::warn_unreadable(root, relative, &error),
    }

    named.sort_unstable();
    walked.entries = named
      .into_iter()
      .map(|(name, is_directory)| {
        let path: PathBuf = relative.join(name);

        if is_directory {
          WalkedEntry::Directory(path)
        } else {
          WalkedEntry::File(path)
        }
      })
      .collect();

    walked
  }

  /// The paths of its directories, in name order.
  pub(crate) fn list_directories(&self) -> Vec<&Path> {
    self
      .entries
      .iter()
      .filter_map(|entry| match entry {
        WalkedEntry::Directory(path) => Some(path.as_path()),
        WalkedEntry::File(_) => None,
      })
      .collect()
  }

  /// Takes one entry, unless it is left out: a file or directory into `named`, by its name and whether it is a
  /// directory, a journal into its own list.
  fn take(&mut self, relative: &Path, entry: &DirEntry, named: &mut Vec<(OsString, bool)>) -> io::Result<()> {
    let name: OsString = entry.file_name();

    if name == Self::GIT_NAME {
      return Ok(());
    }

    let kind: FileType = entry.file_type()?;

    if !StagedFile::is_sibling(&name) {
      if kind.is_dir() || kind.is_file() {
        named.push((name, kind.is_dir()));
      }
    } else if kind.is_file() && name.to_str().is_some_and(XrayDiskJournal::is_journal) {
      self.journals.push(relative.join(name));
    }

    Ok(())
  }

  fn warn_unreadable(root: &Path, relative: &Path, error: &io::Error) {
    log::warn!(
      "Skipping unreadable directory entry under {}: {error}",
      format_path(&root.join(relative))
    );
  }
}
