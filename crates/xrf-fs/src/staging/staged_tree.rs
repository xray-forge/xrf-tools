use std::ffi::OsStr;
use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_error::XrfResult;

use crate::host_path::{HostDestination, HostRelativePath};
use crate::staging::{StagedBatch, StagedDirectory};

/// The files one run writes below a destination, by any number of workers, put in place together once all are written.
///
/// Only files already there are worth a staged write each. So a destination that is new or empty is staged as one
/// directory, whose files are written once under their own names; one that holds anything goes through a
/// [`StagedBatch`]. Either way nothing shows before [`Self::publish`], and a tree dropped before it leaves nothing.
pub struct StagedTree {
  root: PathBuf,
  /// Where files are written: `root`, or the directory staged inside it.
  destination: HostDestination,
  directory: Option<StagedDirectory>,
  batch: StagedBatch,
}

impl StagedTree {
  /// Creates the root of `destination` where it is missing, and chooses how files below it are staged.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the root cannot be created, listed, or written into.
  pub fn open(destination: &HostDestination) -> XrfResult<Self> {
    destination.create_root()?;

    let root: PathBuf = destination.get_root().to_path_buf();
    let directory: Option<StagedDirectory> = StagedDirectory::create(&root)?;

    Ok(Self {
      destination: destination.with_root(directory.as_ref().map_or(root.as_path(), StagedDirectory::get_path)),
      root,
      directory,
      batch: StagedBatch::default(),
    })
  }

  /// Creates the directory `relative` names and returns the path [`Self::write_file_in`] takes for it.
  ///
  /// # Errors
  ///
  /// As [`HostDestination::create_directory`].
  pub fn create_directory(&self, relative: &HostRelativePath) -> XrfResult<PathBuf> {
    self.destination.create_directory(relative)
  }

  /// Writes what `write` streams as the file `relative` names, creating the directories above it. A link in its place
  /// is written through, or refused, as the destination's policy says. Of two files written to one place, the later
  /// stands.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when `relative` names no file, or a component on the way down is refused; what `write`
  /// answers with; or an IO error naming the file.
  pub fn write_file(&self, relative: &HostRelativePath, write: impl FnOnce(&mut File) -> XrfResult) -> XrfResult {
    let (parent, name) = self.destination.create_parent(relative)?;

    self.write_file_in(&parent, name, write)
  }

  /// Writes `name` as [`Self::write_file`] does, inside a directory [`Self::create_directory`] answered with.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when `parent` is not below the destination, or `name` is not a safe file name; else as
  /// [`Self::write_file`].
  pub fn write_file_in(&self, parent: &Path, name: &OsStr, write: impl FnOnce(&mut File) -> XrfResult) -> XrfResult {
    let path: PathBuf = self.destination.resolve_file_in(parent, name)?;

    let Some(directory) = &self.directory else {
      return self.batch.stage_with(&path, write);
    };

    let written: XrfResult = match File::create_new(&path) {
      Ok(mut file) => write(&mut file),
      // Another worker may still be writing the file of this name, or of one the host takes for it, so this one waits
      // beside it and replaces it once all are written.
      Err(error) if error.kind() == ErrorKind::AlreadyExists => return self.batch.stage_with(&path, write),
      Err(error) => Err(error.into()),
    };

    written.map_err(|error| {
      // Named by the place it was meant for, as the staged one is gone by the time anyone reads this.
      let below: &Path = path.strip_prefix(directory.get_path()).unwrap_or(&path);

      StagedBatch::name_failure(&self.root.join(below), error)
    })
  }

  /// Puts every file in place.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming what could not be put in place; what was before it stays.
  pub fn publish(self) -> XrfResult {
    self.batch.publish()?;

    if let Some(directory) = self.directory {
      directory.publish()?;
    }

    Ok(())
  }
}
