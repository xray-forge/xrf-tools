use std::path::{Path, PathBuf};

use crate::dialog_file::DialogFile;

/// Parsed dialog file of a project, with the place the engine finds it at.
#[derive(Debug)]
pub struct DialogProjectFile {
  pub(super) logical_path: String,
  pub(super) physical_path: Option<PathBuf>,
  pub(super) file: DialogFile,
}

impl DialogProjectFile {
  /// Returns the logical path, which is the project's key for the file.
  pub fn get_logical_path(&self) -> &str {
    &self.logical_path
  }

  /// Returns the host path of a loose file, or `None` for an archived one.
  pub fn get_physical_path(&self) -> Option<&Path> {
    self.physical_path.as_deref()
  }

  /// Returns whether an edit can be written back.
  pub fn is_editable(&self) -> bool {
    self.physical_path.is_some()
  }

  pub fn get_file(&self) -> &DialogFile {
    &self.file
  }
}
