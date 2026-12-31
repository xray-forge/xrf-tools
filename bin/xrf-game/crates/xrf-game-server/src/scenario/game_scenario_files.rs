use std::path::{Path, PathBuf};

use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_fs::walkdir::{DirEntry, WalkDir};

/// Files of scenarios on the host's disk, outside the game's tree.
pub(crate) struct GameScenarioFiles;

impl GameScenarioFiles {
  /// Reads the files at `paths` as one layer: each file named, and every `*.ltx` at any depth of each directory. One
  /// that several paths lead to is read once.
  ///
  /// # Errors
  ///
  /// Returns an error for a path that is not there, a directory without such a file, and what cannot be read.
  pub(crate) fn read(paths: &[PathBuf]) -> XrfResult<DefinitionLayer> {
    // As they are written, by where they lead.
    let mut files: BTreeMap<PathBuf, PathBuf> = BTreeMap::new();

    for path in paths {
      let listed: Vec<PathBuf> = if path.is_dir() {
        Self::list_files(path)?
      } else {
        vec![path.clone()]
      };

      for file in listed {
        files.entry(xrf_fs::resolve_absolute_path(&file)?).or_insert(file);
      }
    }

    Ok(DefinitionLayer {
      files: files
        .values()
        .map(|file| {
          Ok(DefinitionSource {
            path: format_path(file).to_string(),
            bytes: xrf_fs::read_file(file, "Scenario file was not read")?,
          })
        })
        .collect::<XrfResult<_>>()?,
    })
  }

  fn list_files(directory: &Path) -> XrfResult<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = Vec::new();

    for entry in WalkDir::new(directory) {
      let entry: DirEntry = entry.map_err(|error| {
        XrfError::invalid(format!(
          "the directory {} cannot be searched: {error}",
          format_path(directory)
        ))
      })?;

      if entry.path().is_file() && XrayExtension::Ltx.matches_path(entry.path()) {
        files.push(entry.into_path());
      }
    }

    if files.is_empty() {
      return Err(XrfError::invalid(format!(
        "the directory {} has no '*.ltx' file of scenarios",
        format_path(directory)
      )));
    }

    Ok(files)
  }
}
