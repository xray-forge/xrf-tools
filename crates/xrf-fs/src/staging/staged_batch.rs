use std::fs;
use std::io::{Error as IoError, Result as IoResult};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use xrf_collections::OrderedMap;

use crate::host_path::format_path;
use crate::staging::{DriveFlush, StagedFile};

/// Files staged one by one, by any number of workers, and put in place together once all are written.
///
/// Until [`Self::publish`] no target changes, and a batch dropped before it leaves none of what it staged. Replacing
/// files is as safe as [`StagedFile::write`] makes it and waits for the disk once rather than once a file. A file that
/// was not there has no earlier content to lose, so nothing waits for it: a power loss soon after can leave it
/// incomplete.
#[derive(Debug, Default)]
pub struct StagedBatch {
  files: Mutex<Vec<StagedFile>>,
}

impl StagedBatch {
  /// Writes `contents` beside `target`, whose directory must exist, to take its place once the batch is published.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming `target`, with nothing left beside it, when the content cannot be written.
  pub fn stage(&self, target: &Path, contents: &[u8]) -> IoResult<()> {
    let staged: StagedFile =
      StagedFile::stage_for_batch(target, contents).map_err(|error| Self::name_error(target, &error))?;

    self.files.lock().unwrap_or_else(PoisonError::into_inner).push(staged);

    Ok(())
  }

  /// Stages a file as [`Self::stage`] does, creating the directories above it where they are missing.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming `target` when the directories cannot be created, or as [`Self::stage`] does.
  pub fn stage_creating_directories(&self, target: &Path, contents: &[u8]) -> IoResult<()> {
    if let Some(parent) = target.parent() {
      fs::create_dir_all(parent).map_err(|error| Self::name_error(target, &error))?;
    }

    self.stage(target, contents)
  }

  /// What `target` is to hold once the batch is published, or none where nothing is staged for it.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the staged file cannot be read.
  pub fn read(&self, target: &Path) -> IoResult<Option<Vec<u8>>> {
    self
      .files
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .iter()
      .rev()
      .find(|file| file.get_target() == target)
      .map(|file| fs::read(file.get_staged_path()))
      .transpose()
  }

  /// Puts every staged file in place, in the order they were staged.
  ///
  /// # Errors
  ///
  /// Returns an IO error, before any target changed, when the drive refuses what was staged; or one naming the target
  /// that could not be replaced, where those before it are and the rest keep what they held.
  pub fn publish(self) -> IoResult<()> {
    let files: Vec<StagedFile> = self.files.into_inner().unwrap_or_else(PoisonError::into_inner);
    // One replacement a directory: enough to reach every drive, as a directory never spans two.
    let mut directories: OrderedMap<PathBuf, PathBuf> = OrderedMap::default();

    for file in files.iter().filter(|file| file.is_replacement()) {
      if let Some(directory) = StagedFile::find_parent_directory(file.get_target())
        && !directories.contains_key(directory)
      {
        directories.insert(directory.to_path_buf(), file.get_staged_path().to_path_buf());
      }
    }

    DriveFlush::flush(directories.values().map(PathBuf::as_path))?;

    for file in files {
      let target: PathBuf = file.get_target().to_path_buf();

      file
        .move_into_place()
        .map_err(|error| Self::name_error(&target, &error))?;
    }

    DriveFlush::sync_directories(&directories.keys().map(PathBuf::as_path).collect::<Vec<&Path>>());

    Ok(())
  }

  /// `error` with the file it is about, which a caller holding many could not tell.
  fn name_error(target: &Path, error: &IoError) -> IoError {
    IoError::new(
      error.kind(),
      format!("'{}' was not written: {error}", format_path(target)),
    )
  }
}
