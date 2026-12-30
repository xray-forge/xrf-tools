use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

/// glTF file of a tree.
pub(crate) struct ModelFile {
  pub(crate) path: PathBuf,
  /// Place in the tree.
  pub(crate) place: XrayLogicalPath,
}

impl ModelFile {
  /// Returns the place as messages show it.
  pub(crate) fn format_place(&self) -> String {
    self.place.as_str().replace('\\', "/")
  }

  /// Reads the file.
  ///
  /// # Errors
  ///
  /// Returns an error when it does not read.
  pub(crate) fn read(&self) -> XrfResult<Vec<u8>> {
    xrf_fs::read_file(&self.path, "Model was not read")
  }

  /// Reads a file that this one names by its path from its own directory.
  ///
  /// # Errors
  ///
  /// Returns an error when it does not read.
  pub(crate) fn read_beside(&self, path: &str) -> XrfResult<Vec<u8>> {
    xrf_fs::read_file(&self.locate_beside(path), "A file that the model names was not read")
  }

  /// Returns the host path of a file that this one names by its path from its own directory.
  pub(crate) fn locate_beside(&self, path: &str) -> PathBuf {
    self.path.with_file_name(path)
  }

  /// Returns the place in the tree of a file that this one names, in parts, or `None` when it is outside the tree.
  pub(crate) fn place_beside(&self, path: &str) -> Option<Vec<String>> {
    let mut parts: Vec<String> = self.place.as_str().split('\\').map(String::from).collect();

    parts.pop();

    for part in path.split(['/', '\\']) {
      match part {
        ".." => {
          parts.pop()?;
        }
        "." | "" => {}
        part => parts.push(part.to_lowercase()),
      }
    }

    Some(parts)
  }
}
