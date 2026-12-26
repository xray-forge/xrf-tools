use std::ffi::{OsStr, OsString};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{Error as IoError, ErrorKind, Result as IoResult, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::host_path::format_path;
use crate::staging::DriveFlush;
#[cfg(feature = "staging-faults")]
use crate::staging::StagingFaults;

/// Sequence number that keeps the sibling names of this process distinct.
static SIBLING_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// New content of a file, written in a sibling of its target and not yet in place. Dropping it unpublished removes the
/// sibling.
#[derive(Debug)]
pub struct StagedFile {
  target: PathBuf,
  staged: PathBuf,
  /// Whether the target existed when this was staged.
  is_replacement: bool,
  is_published: bool,
}

impl StagedFile {
  /// Writes a complete file beside `path`, then moves it into place.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the staged file cannot be created, written, synced, or moved into place.
  pub fn write(path: &Path, contents: &[u8]) -> IoResult<()> {
    Self::stage(path, &Self::name_sibling(path, "tmp")?, contents)?.publish()
  }

  /// Writes a file as [`Self::write`] does, creating missing directories above it.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the directories cannot be created, or as [`Self::write`] does.
  pub fn write_creating_directories(path: &Path, contents: &[u8]) -> IoResult<()> {
    if let Some(parent) = path.parent() {
      fs::create_dir_all(parent)?;
    }

    Self::write(path, contents)
  }

  /// Writes and syncs `contents` at `staged`, a name from [`Self::name_sibling`], to replace `target` once published. A
  /// replacement inherits the permissions of `target`.
  ///
  /// # Errors
  ///
  /// Returns an IO error, with nothing left at `staged`, when it cannot be created, written or synced.
  pub fn stage(target: &Path, staged: &Path, contents: &[u8]) -> IoResult<Self> {
    Self::stage_with(target, staged, |file| file.write_all(contents))
  }

  /// Stages a file as [`Self::stage`] does, streamed by `write`, for content too large to hold in memory.
  ///
  /// # Errors
  ///
  /// Returns the error of `write`, or an IO error when the file cannot be created or synced; nothing is left at
  /// `staged`.
  pub fn stage_with<E: From<IoError>>(
    target: &Path,
    staged: &Path,
    write: impl FnOnce(&mut File) -> Result<(), E>,
  ) -> Result<Self, E> {
    let (staged_file, file): (Self, File) = Self::create(target, staged, write)?;

    file.sync_all()?;

    Ok(staged_file)
  }

  /// Stages a file streamed by `write` for a batch. A replacement is handed to its drive and becomes durable when the
  /// batch flushes; a new file is not synced.
  pub(crate) fn stage_for_batch<E: From<IoError>>(
    target: &Path,
    write: impl FnOnce(&mut File) -> Result<(), E>,
  ) -> Result<Self, E> {
    let staged: PathBuf = Self::name_sibling(target, "tmp")?;
    let (staged_file, file): (Self, File) = Self::create(target, &staged, write)?;

    if staged_file.is_replacement {
      DriveFlush::hand_over(&file)?;
    }

    Ok(staged_file)
  }

  /// Creates and writes the file at `staged` without syncing it. Dropping the returned value removes the file.
  fn create<E: From<IoError>>(
    target: &Path,
    staged: &Path,
    write: impl FnOnce(&mut File) -> Result<(), E>,
  ) -> Result<(Self, File), E> {
    // Only a replacement inherits permissions; a new file takes the platform default.
    let replaced: Option<Metadata> = fs::metadata(target).ok();

    // Refused before the rename, because a batch has already replaced other files by then.
    if replaced.as_ref().is_some_and(Metadata::is_dir) {
      return Err(E::from(IoError::new(
        ErrorKind::IsADirectory,
        format!("{} is a directory", format_path(target)),
      )));
    }

    let mut file: File = OpenOptions::new().write(true).create_new(true).open(staged)?;
    // From here on a failure removes the staged file, after closing it.
    let staged_file: Self = Self {
      target: target.to_path_buf(),
      staged: staged.to_path_buf(),
      is_replacement: replaced.is_some(),
      is_published: false,
    };

    if let Err(error) = Self::fill(&mut file, replaced.as_ref(), write) {
      drop(file);

      return Err(error);
    }

    Ok((staged_file, file))
  }

  /// Writes the content of a staged file and copies the permissions of the file it replaces.
  fn fill<E: From<IoError>>(
    file: &mut File,
    replaced: Option<&Metadata>,
    write: impl FnOnce(&mut File) -> Result<(), E>,
  ) -> Result<(), E> {
    write(file)?;

    #[cfg(feature = "staging-faults")]
    if let Some(error) = StagingFaults::take_write_failure() {
      return Err(E::from(error));
    }

    if let Some(metadata) = replaced {
      file.set_permissions(metadata.permissions())?;
    }

    Ok(())
  }

  /// Stages a file already written on the volume of `target`, by moving it to a [`Self::name_sibling`] name and syncing
  /// it. A replacement inherits the permissions of `target`.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the file cannot be moved, synced or given the permissions of `target`.
  pub fn adopt(target: &Path, written: &Path) -> IoResult<Self> {
    let staged: PathBuf = Self::name_sibling(target, "staged")?;

    fs::rename(written, &staged)?;

    let replaced: Option<Metadata> = fs::metadata(target).ok();
    // From here on a failure removes the staged file, after closing it.
    let staged_file: Self = Self {
      target: target.to_path_buf(),
      staged,
      is_replacement: replaced.is_some(),
      is_published: false,
    };
    let file: File = OpenOptions::new().write(true).open(&staged_file.staged)?;

    if let Some(metadata) = replaced {
      file.set_permissions(metadata.permissions())?;
    }

    file.sync_all()?;

    Ok(staged_file)
  }

  /// Returns an unused hidden name beside `path`, `.<name>.xrf-<purpose>-<pid>-<n>`, which [`Self::is_sibling`]
  /// recognizes. `purpose` is a short word such as `tmp`, `staged` or `replaced`.
  ///
  /// # Errors
  ///
  /// Returns an invalid-input error when `path` has no file name or no parent directory.
  pub fn name_sibling(path: &Path, purpose: &str) -> IoResult<PathBuf> {
    let parent: &Path = path.parent().ok_or_else(|| {
      IoError::new(
        ErrorKind::InvalidInput,
        format!("File has no parent directory: {}", format_path(path)),
      )
    })?;
    let file_name: &OsStr = path.file_name().ok_or_else(|| {
      IoError::new(
        ErrorKind::InvalidInput,
        format!("File has no name: {}", format_path(path)),
      )
    })?;

    loop {
      let sequence: u64 = SIBLING_SEQUENCE.fetch_add(1, Ordering::Relaxed);
      let mut sibling_name: OsString = OsString::from(".");

      sibling_name.push(file_name);
      sibling_name.push(format!(".xrf-{purpose}-{}-{sequence}", process::id()));

      let sibling: PathBuf = parent.join(sibling_name);

      // A killed run leaves its siblings behind, and a later process can get the same id.
      if fs::symlink_metadata(&sibling).is_err() {
        return Ok(sibling);
      }
    }
  }

  /// Returns whether a file name has the form [`Self::name_sibling`] gives: hidden and containing `.xrf-`.
  pub fn is_sibling(name: &OsStr) -> bool {
    name
      .to_str()
      .is_some_and(|name| name.starts_with('.') && name.contains(".xrf-"))
  }

  /// Syncs the directory holding `path`, so a rename in it survives a power loss. Best effort: a failure is only
  /// logged.
  pub fn sync_parent_directory(path: &Path) {
    if let Some(parent) = Self::find_parent_directory(path) {
      DriveFlush::sync_directories(&[parent]);
    }
  }

  /// Returns the directory holding `path`, or `None` for a root. A bare file name gives `.`, because its empty parent
  /// cannot be opened.
  pub(crate) fn find_parent_directory(path: &Path) -> Option<&Path> {
    path.parent().map(|parent| {
      if parent.as_os_str().is_empty() {
        Path::new(".")
      } else {
        parent
      }
    })
  }

  pub fn get_target(&self) -> &Path {
    &self.target
  }

  pub fn get_staged_path(&self) -> &Path {
    &self.staged
  }

  /// Returns whether the target existed when this was staged.
  pub(crate) fn is_replacement(&self) -> bool {
    self.is_replacement
  }

  /// Renames the staged content over its target, then syncs the directory entry. The target holds the old content or
  /// the new one at every instant.
  ///
  /// # Errors
  ///
  /// Returns an IO error, with the staged file removed and the target unchanged, when the rename fails.
  pub fn publish(self) -> IoResult<()> {
    let target: PathBuf = self.target.clone();

    self.move_into_place()?;
    Self::sync_parent_directory(&target);

    Ok(())
  }

  /// Renames the staged content over its target as [`Self::publish`] does, without syncing the directory entry.
  pub(crate) fn move_into_place(mut self) -> IoResult<()> {
    #[cfg(feature = "staging-faults")]
    if let Some(error) = StagingFaults::take_publish_failure() {
      return Err(error);
    }

    // `fs::rename` replaces an existing file on every platform, on Windows through `MOVEFILE_REPLACE_EXISTING`.
    fs::rename(&self.staged, &self.target)?;

    self.is_published = true;

    Ok(())
  }
}

impl Drop for StagedFile {
  fn drop(&mut self) {
    if !self.is_published {
      let _ = fs::remove_file(&self.staged);
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::Path;

  use super::StagedFile;

  #[test]
  fn finds_the_current_directory_above_a_bare_file_name() {
    assert_eq!(
      StagedFile::find_parent_directory(Path::new("report.txt")),
      Some(Path::new("."))
    );
    assert_eq!(
      StagedFile::find_parent_directory(&Path::new("output").join("report.txt")),
      Some(Path::new("output"))
    );
  }
}
