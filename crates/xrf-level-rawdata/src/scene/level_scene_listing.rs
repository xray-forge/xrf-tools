use std::fs::DirEntry;
use std::io::Error as IoError;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

/// Files of a level's directory a step reads by what their names hold rather than by a name it knows: those of
/// `directory` whose name `takes` accepts, such as the parts the Build cuts out of the geometry, numbered as it found
/// them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LevelSceneListing {
  /// The directory under the level's, by its name.
  pub(crate) directory: &'static str,
  pub(crate) takes: fn(&str) -> bool,
}

impl LevelSceneListing {
  /// The files of the level in `level` it names, by their paths in the level's directory, in name order; none where
  /// the level has no such directory.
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

    for entry in std::fs::read_dir(&directory).map_err(unlisted)? {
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
