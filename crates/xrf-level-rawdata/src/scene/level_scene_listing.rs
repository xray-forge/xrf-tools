use std::io::Error as IoError;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{DirEntry, format_path};

/// Files of `directory` that a step reads by name pattern, such as the numbered parts the Build cuts out of the
/// geometry.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LevelSceneListing {
  /// Name of the directory in the level's.
  pub(crate) directory: &'static str,
  pub(crate) takes: fn(&str) -> bool,
}

impl LevelSceneListing {
  /// Lists the matching files of the directory `level` by path in it, sorted by name; empty where it has no such
  /// directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be listed.
  pub(crate) fn list(&self, level: &Path) -> XrfResult<Vec<String>> {
    let directory: PathBuf = level.join(self.directory);

    if !directory.is_dir() {
      return Ok(Vec::new());
    }

    let mut names: Vec<String> = Vec::new();
    let unlisted = |error: IoError| {
      XrfError::io(
        format!("{} was not listed: {error}", format_path(&directory)),
        error.kind(),
      )
    };

    for entry in xrf_fs::read_dir(&directory).map_err(unlisted)? {
      let entry: DirEntry = entry.map_err(unlisted)?;

      if let Some(name) = entry.file_name().to_str()
        && (self.takes)(name)
        && entry.path().is_file()
      {
        names.push(format!("{}/{name}", self.directory));
      }
    }

    names.sort_unstable();

    Ok(names)
  }
}
