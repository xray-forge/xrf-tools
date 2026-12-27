use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use xrf_fs::{DirEntry, FileType, StagedFile, format_path};

use crate::change::XrayDiskJournal;
use crate::source::directory::WalkedEntry;

/// Content of one directory of a loose tree, without its subdirectories' content, with paths relative to the tree's
/// root. Directory links, `.git` and hidden staging siblings (`.<name>.xrf-…`) are left out, so none of them is ever
/// entered.
#[derive(Debug, Default)]
pub(crate) struct WalkedDirectory {
  /// Files and directories in name order.
  pub(crate) entries: Vec<WalkedEntry>,
  /// Journals of running or interrupted commits.
  pub(crate) journals: Vec<PathBuf>,
  /// Whether something that exists could not be read, so entries may be missing.
  pub(crate) is_partial: bool,
}

impl WalkedDirectory {
  /// Name of a Git repository's directory, or of the file naming one in a worktree. The engine registers neither,
  /// because it skips hidden files on Windows and `glob` skips dot names elsewhere.
  pub(crate) const GIT_NAME: &'static str = ".git";

  /// Reads the directory at `relative` below `root`, skipping unreadable entries with a warning.
  pub(crate) fn read(root: &Path, relative: &Path) -> Self {
    let mut walked: Self = Self::default();
    let mut named: Vec<(OsString, bool)> = Vec::new();

    match xrf_fs::read_dir(root.join(relative)) {
      Ok(entries) => {
        for entry in entries {
          if let Err(error) = entry.and_then(|entry| walked.take(relative, &entry, &mut named)) {
            walked.skip_unreadable(root, relative, &error);
          }
        }
      }
      Err(error) => walked.skip_unreadable(root, relative, &error),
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

  /// Returns the paths of the subdirectories in name order.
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

  /// Takes one entry unless it is left out: a file or directory goes into `named` with whether it is a directory, and a
  /// journal into its own list.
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

  /// Warns of an unreadable entry. One that is gone leaves the read whole.
  fn skip_unreadable(&mut self, root: &Path, relative: &Path, error: &io::Error) {
    self.is_partial |= error.kind() != io::ErrorKind::NotFound;

    log::warn!(
      "Skipping unreadable directory entry under {}: {error}",
      format_path(&root.join(relative))
    );
  }
}
