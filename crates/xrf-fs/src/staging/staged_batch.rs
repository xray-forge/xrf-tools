use std::fmt::Display;
use std::fs::{self, File};
use std::io::{Error as IoError, Result as IoResult, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use xrf_collections::{HashSet, OrderedMap};
use xrf_error::{XrfError, XrfResult};

use crate::host_path::format_path;
use crate::staging::{DriveFlush, StagedFile};

/// Files staged by any number of workers and put in place together once all are written.
///
/// No target changes before [`Self::publish`], and a batch dropped before it removes what it staged. Replaced files are
/// as durable as with [`StagedFile::write`], but the batch waits for the disk once. New files are not synced, so a
/// power loss soon after can leave one incomplete.
#[derive(Debug, Default)]
pub struct StagedBatch {
  files: Mutex<Vec<StagedFile>>,
}

impl StagedBatch {
  /// Writes `contents` beside `target`, whose directory must exist, to replace it when the batch is published.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming `target`, with nothing left beside it, when the content cannot be written.
  pub fn stage(&self, target: &Path, contents: &[u8]) -> IoResult<()> {
    self.hold(
      StagedFile::stage_for_batch(target, |file| file.write_all(contents))
        .map_err(|error| Self::name_error(target, &error))?,
    );

    Ok(())
  }

  /// Stages a file as [`Self::stage`] does, streamed by `write`, for content too large to hold in memory.
  ///
  /// # Errors
  ///
  /// Returns the error of `write` or of staging, with nothing left beside `target`; an IO error names `target`.
  pub fn stage_with(&self, target: &Path, write: impl FnOnce(&mut File) -> XrfResult) -> XrfResult {
    self.hold(StagedFile::stage_for_batch(target, write).map_err(|error| Self::name_failure(target, error))?);

    Ok(())
  }

  /// Stages a file as [`Self::stage`] does, creating missing directories above it.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming `target` when the directories cannot be created or the content cannot be written.
  pub fn stage_creating_directories(&self, target: &Path, contents: &[u8]) -> IoResult<()> {
    if let Some(parent) = target.parent() {
      fs::create_dir_all(parent).map_err(|error| Self::name_error(target, &error))?;
    }

    self.stage(target, contents)
  }

  /// Reads the content last staged for `target`, or returns `None` when nothing is.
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

  /// Removes what was staged for each of `targets`, if anything, which publishing then leaves as they are.
  ///
  /// Every staged file is looked at once, so give up all of them in one call.
  pub fn discard(&self, targets: &HashSet<PathBuf>) {
    self
      .files
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .retain(|file| !targets.contains(file.get_target()));
  }

  /// Puts every staged file in place, in the order they were staged.
  ///
  /// # Errors
  ///
  /// Returns an IO error before any target changes when the drive refuses the staged content, or one naming a target
  /// that could not be replaced; the targets before it stay replaced and the rest keep their content.
  pub fn publish(self) -> IoResult<()> {
    let files: Vec<StagedFile> = self.files.into_inner().unwrap_or_else(PoisonError::into_inner);
    // Flushing one replacement per directory reaches every drive, because a directory never spans two.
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

  fn hold(&self, file: StagedFile) {
    self.files.lock().unwrap_or_else(PoisonError::into_inner).push(file);
  }

  /// Adds the target's path to an IO error; other errors pass through unchanged.
  pub(crate) fn name_failure(target: &Path, error: XrfError) -> XrfError {
    match error {
      XrfError::Io { message, kind } => XrfError::io(Self::describe_error(target, &message), kind),
      error => error,
    }
  }

  /// Adds the target's path to `error`.
  fn name_error(target: &Path, error: &IoError) -> IoError {
    IoError::new(error.kind(), Self::describe_error(target, error))
  }

  fn describe_error(target: &Path, error: &impl Display) -> String {
    format!("'{}' was not written: {error}", format_path(target))
  }
}
