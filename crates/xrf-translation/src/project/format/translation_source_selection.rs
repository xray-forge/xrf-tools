use std::path::{Path, PathBuf};

use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_fs::walkdir::{DirEntry, WalkDir};

use crate::json::translation_source_name::TranslationSourceName;

/// Selection of the sources a format run reads.
pub(crate) struct TranslationSourceSelection;

impl TranslationSourceSelection {
  /// Lists the sources `paths` select, sorted and without repeats.
  ///
  /// A directory is walked for JSON sources. A file named explicitly is taken whatever its extension, and fails later
  /// if it does not parse.
  ///
  /// # Errors
  ///
  /// Returns an error when a path does not exist, a directory cannot be walked, or the paths select nothing, since a
  /// renamed directory would otherwise pass a check.
  pub(crate) fn select(paths: &[PathBuf]) -> XrfResult<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut visited: HashSet<PathBuf> = HashSet::new();

    for path in paths {
      Self::select_path(path, &mut files, &mut visited)?;
    }

    if files.is_empty() {
      return Err(XrfError::invalid(format!(
        "No translation sources to format at {}. Check the path.",
        Self::describe(paths)
      )));
    }

    files.sort();

    Ok(files)
  }

  /// Adds the JSON sources of a directory, or a file as given.
  fn select_path(path: &Path, files: &mut Vec<PathBuf>, visited: &mut HashSet<PathBuf>) -> XrfResult<()> {
    if path.is_dir() {
      for entry in WalkDir::new(path) {
        // A filesystem loop is a walk error without an IO source.
        let entry: DirEntry = entry.map_err(|error| {
          let message: String = error.to_string();

          match error.into_io_error() {
            Some(io_error) => XrfError::from(io_error),
            None => XrfError::invalid(message),
          }
        })?;

        let entry_path: &Path = entry.path();

        if entry_path.is_file() && TranslationSourceName::is_path(entry_path) && visited.insert(entry_path.into()) {
          files.push(entry_path.into());
        }
      }

      return Ok(());
    }

    if !path.exists() {
      return Err(XrfError::not_found(format!(
        "Failed to format translations, provided path does not exist: {}",
        format_path(path)
      )));
    }

    if visited.insert(path.to_path_buf()) {
      files.push(path.to_path_buf());
    }

    Ok(())
  }

  /// Lists the paths for an error message.
  fn describe(paths: &[PathBuf]) -> String {
    paths
      .iter()
      .map(|path| format!("'{}'", format_path(path)))
      .collect::<Vec<String>>()
      .join(", ")
  }
}
