use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use walkdir::{DirEntry, WalkDir};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{format_path, format_portable_path};

use crate::parse::declaration::ExternDeclarationParser;
use crate::parse::declaration_file::DeclarationFile;

/// Finds the sources a declarations root publishes externs from.
pub(crate) struct DeclarationTree;

impl DeclarationTree {
  /// Directories a declarations tree never holds sources in.
  const SKIPPED_DIRECTORIES: [&'static str; 4] = [".git", "node_modules", "target", "dist"];

  /// A directory whose sources are tests, whatever they declare.
  const TEST_DIRECTORY: &'static str = "__test__";

  /// Parts of a file name that mark a source as a test's, whatever case they are written in.
  const TEST_MARKS: [&'static str; 2] = [".test.", ".spec."];

  /// Every source under `root` that calls `extern`, in path order.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the root is not a directory, or when it or a source cannot be read.
  pub(crate) fn list_files(root: &Path) -> XrfResult<Vec<DeclarationFile>> {
    if !root.is_dir() {
      return Err(XrfError::io(
        format!("Extern source root '{}' is not a directory.", format_path(root)),
        ErrorKind::NotADirectory,
      ));
    }

    let mut files: Vec<DeclarationFile> = Vec::new();

    for entry in WalkDir::new(root).into_iter().filter_entry(Self::should_visit) {
      let entry: DirEntry = entry.map_err(|error| {
        XrfError::io(
          format!("Failed to walk extern sources: {error}"),
          error.io_error().map_or(ErrorKind::Other, std::io::Error::kind),
        )
      })?;

      if !Self::is_source_path(entry.path()) {
        continue;
      }

      let text: String = fs::read_to_string(entry.path()).map_err(|error| {
        XrfError::io(
          format!("Failed to read extern source '{}': {error}", format_path(entry.path())),
          error.kind(),
        )
      })?;

      if Self::contains_extern_call(&text) {
        let relative: &Path = entry
          .path()
          .strip_prefix(root)
          .expect("a walked path lies under the root it was walked from");

        files.push(DeclarationFile {
          path: format_portable_path(relative),
          location: entry.into_path(),
          text,
        });
      }
    }

    files.sort_by(|left, right| left.location.cmp(&right.location));

    Ok(files)
  }

  /// Whether to look inside a walked directory. The root is always walked, whatever it is called.
  fn should_visit(entry: &DirEntry) -> bool {
    entry.depth() == 0
      || !entry.file_type().is_dir()
      || !entry
        .file_name()
        .to_str()
        .is_some_and(|name| Self::SKIPPED_DIRECTORIES.contains(&name))
  }

  /// Whether the file at `path` can declare externs for the game.
  ///
  /// The whole path is judged, so a root that itself lies in a test directory publishes nothing either.
  fn is_source_path(path: &Path) -> bool {
    XrayExtension::Ts.matches_path(path)
      && !path.file_name().is_some_and(|name| {
        let name: String = name.to_string_lossy().to_ascii_lowercase();

        Self::TEST_MARKS.iter().any(|mark| name.contains(mark))
      })
      && !path
        .components()
        .any(|component| component.as_os_str() == Self::TEST_DIRECTORY)
  }

  /// Whether a source's text holds a call of `extern`, which spares parsing one that does not.
  fn contains_extern_call(text: &str) -> bool {
    text
      .match_indices(ExternDeclarationParser::CALLEE)
      .any(|(offset, callee)| text[offset + callee.len()..].trim_start().starts_with('('))
  }
}
