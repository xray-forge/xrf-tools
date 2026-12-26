use std::ffi::OsStr;
use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_error::XrfResult;

use crate::host_path::{HostDestination, HostRelativePath};
use crate::staging::{StagedBatch, StagedDirectory};

/// Files a run writes below a destination, by any number of workers, put in place together once all are written.
///
/// An empty destination is staged as one hidden directory, whose top-level entries are renamed out; any other goes
/// through a [`StagedBatch`]. Nothing shows before [`Self::publish`], and a tree dropped before it leaves nothing.
pub struct StagedTree {
  root: PathBuf,
  /// Destination of the writes: `root`, or the directory staged inside it.
  destination: HostDestination,
  directory: Option<StagedDirectory>,
  batch: StagedBatch,
}

impl StagedTree {
  /// Creates the root of `destination` when it is missing, and chooses how the files below it are staged.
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

  /// Creates the directory `relative` and returns the path to pass to [`Self::write_file_in`].
  ///
  /// # Errors
  ///
  /// Returns an error as [`HostDestination::create_directory`] does.
  pub fn create_directory(&self, relative: &HostRelativePath) -> XrfResult<PathBuf> {
    self.destination.create_directory(relative)
  }

  /// Writes the file `relative`, streamed by `write`, creating the directories above it. A link at that path is written
  /// through or refused, as the destination's policy says. The later of two files written to one path wins.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when `relative` names no file or a component of it is refused, the error of `write`, or
  /// an IO error naming the file.
  pub fn write_file(&self, relative: &HostRelativePath, write: impl FnOnce(&mut File) -> XrfResult) -> XrfResult {
    let (parent, name) = self.destination.create_parent(relative)?;

    self.write_file_in(&parent, name, write)
  }

  /// Writes the file `name` as [`Self::write_file`] does, inside a directory returned by [`Self::create_directory`].
  ///
  /// # Errors
  ///
  /// Returns an invalid error when `parent` is not below the destination or `name` is not a safe file name, or an error
  /// as [`Self::write_file`] does.
  pub fn write_file_in(&self, parent: &Path, name: &OsStr, write: impl FnOnce(&mut File) -> XrfResult) -> XrfResult {
    let path: PathBuf = self.destination.resolve_file_in(parent, name)?;

    let Some(directory) = &self.directory else {
      return self.batch.stage_with(&path, write);
    };

    let written: XrfResult = match File::create_new(&path) {
      Ok(mut file) => write(&mut file),
      // Another worker may still be writing a file the host considers the same, so this one is staged beside it and
      // replaces it on publish.
      Err(error) if error.kind() == ErrorKind::AlreadyExists => return self.batch.stage_with(&path, write),
      Err(error) => Err(error.into()),
    };

    written.map_err(|error| {
      // Names the final path, because the staged one is gone by the time the error is read.
      let below: &Path = path.strip_prefix(directory.get_path()).unwrap_or(&path);

      StagedBatch::name_failure(&self.root.join(below), error)
    })
  }

  /// Puts every file in place.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming a file that could not be put in place; those before it stay.
  pub fn publish(self) -> XrfResult {
    self.batch.publish()?;

    if let Some(directory) = self.directory {
      directory.publish()?;
    }

    Ok(())
  }
}
