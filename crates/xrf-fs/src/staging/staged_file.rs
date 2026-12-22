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

/// Numbers the siblings this process stages, so two of one file never share a name.
static SIBLING_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// A file's next content written and synced in a sibling of it, not yet in its place: the first half of a staged
/// write, for a caller that publishes several files together. Removed when dropped unpublished.
#[derive(Debug)]
pub struct StagedFile {
  target: PathBuf,
  staged: PathBuf,
  /// Whether the target was there when this was staged.
  is_replacement: bool,
  is_published: bool,
}

impl StagedFile {
  /// Writes a complete file beside its destination, then moves it into place.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the staged file cannot be created, written, synced, or moved into place.
  pub fn write(path: &Path, contents: &[u8]) -> IoResult<()> {
    Self::stage(path, &Self::name_sibling(path, "tmp")?, contents)?.publish()
  }

  /// Writes a file as [`Self::write`] does, creating the directories above it where they are missing.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the directories cannot be created, or for anything [`Self::write`] refuses.
  pub fn write_creating_directories(path: &Path, contents: &[u8]) -> IoResult<()> {
    if let Some(parent) = path.parent() {
      fs::create_dir_all(parent)?;
    }

    Self::write(path, contents)
  }

  /// Writes and syncs `contents` at `staged`, a name from [`Self::name_sibling`], to replace `target` once published; a
  /// replacement inherits `target`'s permissions.
  ///
  /// # Errors
  ///
  /// Returns an IO error, with nothing left at `staged`, when it cannot be created, written or synced.
  pub fn stage(target: &Path, staged: &Path, contents: &[u8]) -> IoResult<Self> {
    Self::stage_with(target, staged, |file| file.write_all(contents))
  }

  /// Stages a file streamed by `write` into `staged`, a [`Self::name_sibling`] name, then syncs it. Use it instead of
  /// [`Self::stage`] when the content is too large to hold in memory.
  ///
  /// # Errors
  ///
  /// Returns what `write` answers with, or an IO error when the file cannot be created or synced; nothing is left at
  /// `staged` either way.
  pub fn stage_with<E: From<IoError>>(
    target: &Path,
    staged: &Path,
    write: impl FnOnce(&mut File) -> Result<(), E>,
  ) -> Result<Self, E> {
    let (staged_file, file): (Self, File) = Self::create(target, staged, write)?;

    file.sync_all()?;

    Ok(staged_file)
  }

  /// Stages what `write` streams as one of many files published together: a replacement is handed to the drive and durable once
  /// the batch flushes it, and a new file, which replaces nothing, is not waited for.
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

  /// Creates the file at `staged` and writes it, to be synced by the caller; dropping what it answers removes it.
  fn create<E: From<IoError>>(
    target: &Path,
    staged: &Path,
    write: impl FnOnce(&mut File) -> Result<(), E>,
  ) -> Result<(Self, File), E> {
    // Only a replacement inherits permissions; a new file takes the platform default.
    let replaced: Option<Metadata> = fs::metadata(target).ok();

    // Refused here rather than by the rename, which comes once other files of a batch are already in place.
    if replaced.as_ref().is_some_and(Metadata::is_dir) {
      return Err(E::from(IoError::new(
        ErrorKind::IsADirectory,
        format!("{} is a directory", format_path(target)),
      )));
    }

    let mut file: File = OpenOptions::new().write(true).create_new(true).open(staged)?;
    // From here on a failure removes the file, which is closed first.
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

  /// Writes a staged file's content and gives it the permissions of the file it replaces.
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

  /// Stages a file already written elsewhere on `target`'s volume by moving it beside `target` under a
  /// [`Self::name_sibling`] name and syncing it. A replacement inherits `target`'s permissions.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the file cannot be moved, synced or given `target`'s permissions.
  pub fn adopt(target: &Path, written: &Path) -> IoResult<Self> {
    let staged: PathBuf = Self::name_sibling(target, "staged")?;

    fs::rename(written, &staged)?;

    let replaced: Option<Metadata> = fs::metadata(target).ok();
    // From here on a failure removes the file, which is closed first.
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

  /// A hidden sibling of `path`, no entry having that name yet, for `purpose` (`tmp`, `staged`, `replaced`), named `.<name>.xrf-<purpose>-…` so a
  /// leftover says which file it belonged to and [`Self::is_sibling`] knows it.
  ///
  /// # Errors
  ///
  /// Returns an invalid-input error when `path` names no file in a directory.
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

      // A killed run leaves its siblings, and a later process can be given the same id.
      if fs::symlink_metadata(&sibling).is_err() {
        return Ok(sibling);
      }
    }
  }

  /// Whether a file name is one a staged write stages or sets aside beside a target: hidden, carrying `.xrf-`.
  pub fn is_sibling(name: &OsStr) -> bool {
    name
      .to_str()
      .is_some_and(|name| name.starts_with('.') && name.contains(".xrf-"))
  }

  /// Flushes the directory entry a rename produced, so the replacement survives a power loss too, as far as the
  /// platform lets it.
  pub fn sync_parent_directory(path: &Path) {
    if let Some(parent) = Self::find_parent_directory(path) {
      DriveFlush::sync_directories(&[parent]);
    }
  }

  /// The directory holding `path`, as a path that opens: a bare file name's parent is empty, which names the current
  /// directory though `File::open` finds nothing there. `None` for a root, which has no parent.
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

  /// Whether the target was there when this was staged.
  pub(crate) fn is_replacement(&self) -> bool {
    self.is_replacement
  }

  /// Moves the staged content over its target in one rename, so the target holds the old content or the new one at
  /// every instant, then syncs the directory entry.
  ///
  /// # Errors
  ///
  /// Returns an IO error, with the staged file removed and the target as it was, when the rename fails.
  pub fn publish(self) -> IoResult<()> {
    let target: PathBuf = self.target.clone();

    self.move_into_place()?;
    Self::sync_parent_directory(&target);

    Ok(())
  }

  /// The rename of [`Self::publish`], for a caller that syncs the directory entries of many together.
  pub(crate) fn move_into_place(mut self) -> IoResult<()> {
    #[cfg(feature = "staging-faults")]
    if let Some(error) = StagingFaults::take_publish_failure() {
      return Err(error);
    }

    // One rename on every platform: `fs::rename` replaces an existing destination everywhere Rust supports, Windows
    // included, through `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING`.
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
