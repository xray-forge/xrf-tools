use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::walkdir::{DirEntry, WalkDir};

/// Directory with loose LTX files.
pub(crate) struct LtxDirectory;

impl LtxDirectory {
  /// Lists every `*.ltx` under `path` at any depth, by name.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be read.
  pub(crate) fn list_files(path: &Path) -> XrfResult<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = Vec::new();

    for entry in WalkDir::new(path).sort_by_file_name() {
      // A walk error without an io source, such as a filesystem loop, must fail cleanly.
      let entry: DirEntry = entry.map_err(|error| {
        let message: String = error.to_string();

        match error.into_io_error() {
          Some(io_error) => XrfError::from(io_error),
          None => XrfError::invalid(message),
        }
      })?;

      if entry.path().is_file() && XrayExtension::Ltx.matches_path(entry.path()) {
        files.push(entry.into_path());
      }
    }

    Ok(files)
  }
}
