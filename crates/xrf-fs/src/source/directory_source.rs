use std::fs;
use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};

use crate::host_path::{HostRelativePath, format_path};
use crate::source::file_source::FileSource;

/// Directories searched in order, each file read from the first holding it, as the SDK resolves a path alias (such as
/// `$game_textures$`) over several roots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DirectorySource {
  roots: Vec<PathBuf>,
}

impl DirectorySource {
  pub fn new(roots: Vec<PathBuf>) -> Self {
    Self { roots }
  }

  /// The roots, in the order they are searched.
  pub fn get_roots(&self) -> &[PathBuf] {
    &self.roots
  }
}

impl FileSource for DirectorySource {
  fn read(&self, path: &HostRelativePath) -> XrfResult<Option<Vec<u8>>> {
    for root in &self.roots {
      let file: PathBuf = root.join(path);

      if file.is_file() {
        return fs::read(&file)
          .map(Some)
          .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(&file)), error.kind()));
      }
    }

    Ok(None)
  }

  fn describe(&self) -> String {
    match self.roots.as_slice() {
      [] => String::from("no directory"),
      roots => roots
        .iter()
        .map(|root| format_path(root).to_string())
        .collect::<Vec<String>>()
        .join(", "),
    }
  }
}
