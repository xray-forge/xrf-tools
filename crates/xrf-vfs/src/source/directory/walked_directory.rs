use std::fs::{self, DirEntry, FileType};
use std::io;
use std::path::{Path, PathBuf};

use xrf_fs::{StagedFile, format_path};

use crate::change::XrayDiskJournal;

/// What one directory of a loose tree holds, read without entering the directories below it, every path relative to the
/// tree's root. Directory links and hidden staging siblings (`.<name>.xrf-…`) are left out, so a directory a writer
/// stages a whole tree in is never entered.
#[derive(Debug, Default)]
pub(crate) struct WalkedDirectory {
  pub(crate) files: Vec<PathBuf>,
  pub(crate) directories: Vec<PathBuf>,
  /// The journals of commits under way or cut short.
  pub(crate) journals: Vec<PathBuf>,
}

impl WalkedDirectory {
  /// Reads the directory at `relative` below `root`; what cannot be read is warned about and skipped.
  pub(crate) fn read(root: &Path, relative: &Path) -> Self {
    let mut walked: Self = Self::default();

    match fs::read_dir(root.join(relative)) {
      Ok(entries) => {
        for entry in entries {
          if let Err(error) = entry.and_then(|entry| walked.take(relative, &entry)) {
            Self::warn_unreadable(root, relative, &error);
          }
        }
      }
      Err(error) => Self::warn_unreadable(root, relative, &error),
    }

    walked
  }

  fn take(&mut self, relative: &Path, entry: &DirEntry) -> io::Result<()> {
    let kind: FileType = entry.file_type()?;
    let name = entry.file_name();
    let path: PathBuf = relative.join(&name);

    match (kind.is_dir(), kind.is_file(), StagedFile::is_sibling(&name)) {
      (true, _, false) => self.directories.push(path),
      (_, true, false) => self.files.push(path),
      (_, true, true) if name.to_str().is_some_and(XrayDiskJournal::is_journal) => self.journals.push(path),
      _ => {}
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
