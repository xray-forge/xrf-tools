use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, thread};

use crate::host_path::format_path;
use crate::staging::StagedFile;

/// Content of an empty directory, written in a hidden directory inside it and moved out by renaming the top-level
/// entries. Dropping it removes whatever was not published.
#[derive(Debug)]
pub(crate) struct StagedDirectory {
  target: PathBuf,
  staged: PathBuf,
}

impl StagedDirectory {
  /// Waits before each retry of a rename Windows refuses, as it does while another program, such as a virus scanner,
  /// has a file open inside the directory.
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

  /// Starts staging inside the existing directory `target`, or returns `None` when it holds anything other than the
  /// leftovers of killed runs.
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

  /// Moves everything staged into the target directory.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming an entry that could not be moved, or whose place was taken meanwhile; entries moved
  /// before it stay.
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
