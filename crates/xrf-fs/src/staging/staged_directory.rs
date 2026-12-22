use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, thread};

use crate::host_path::format_path;
use crate::staging::StagedFile;

/// The whole content of a directory that holds nothing yet, written in a hidden directory inside it and moved out in a
/// few renames. Removed when dropped, with whatever was not published.
#[derive(Debug)]
pub(crate) struct StagedDirectory {
  target: PathBuf,
  staged: PathBuf,
}

impl StagedDirectory {
  /// How long to wait before each new try of a rename Windows refuses: it moves no directory while another program, as
  /// a virus scanner reading new files, has a file open in it.
  const RETRY_WAITS: &[Duration] = if cfg!(windows) {
    &[
      Duration::from_millis(50),
      Duration::from_millis(200),
      Duration::from_millis(500),
      Duration::from_millis(1500),
    ]
  } else {
    &[]
  };

  /// Starts staging inside `target`, an existing directory; `None` where it already holds something. What killed runs
  /// left there does not count.
  pub(crate) fn create(target: &Path) -> IoResult<Option<Self>> {
    for entry in fs::read_dir(target)? {
      if !StagedFile::is_sibling(&entry?.file_name()) {
        return Ok(None);
      }
    }

    let staged: PathBuf = StagedFile::name_sibling(&target.join("tree"), "tmp")?;

    fs::create_dir(&staged)?;

    Ok(Some(Self {
      target: target.to_path_buf(),
      staged,
    }))
  }

  pub(crate) fn get_path(&self) -> &Path {
    &self.staged
  }

  /// Moves everything staged into the directory it is for.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming what could not be moved, or what appeared in its place since; what was moved before it
  /// stays.
  pub(crate) fn publish(self) -> IoResult<()> {
    for entry in fs::read_dir(&self.staged)?.collect::<IoResult<Vec<fs::DirEntry>>>()? {
      let target: PathBuf = self.target.join(entry.file_name());

      Self::move_entry(&entry.path(), &target).map_err(|error| {
        IoError::new(
          error.kind(),
          format!("'{}' was not written: {error}", format_path(&target)),
        )
      })?;
    }

    Ok(())
  }

  fn move_entry(staged: &Path, target: &Path) -> IoResult<()> {
    if fs::symlink_metadata(target).is_ok() {
      return Err(IoError::new(
        ErrorKind::AlreadyExists,
        "another program put it there meanwhile",
      ));
    }

    for wait in Self::RETRY_WAITS {
      match fs::rename(staged, target) {
        Err(error) if error.kind() == ErrorKind::PermissionDenied => thread::sleep(*wait),
        result => return result,
      }
    }

    fs::rename(staged, target)
  }
}

impl Drop for StagedDirectory {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.staged);
  }
}
