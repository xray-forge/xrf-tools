use std::path::{Path, PathBuf};

use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_fs::walkdir::{DirEntry, WalkDir};
use xrf_vfs::{XrayAsset, XrayAssetContainer, XrayAssetType, XraySearch};

use crate::ltx_installation::LtxInstallation;

/// Files a formatting run rewrites, and the archived configs it declines.
pub(crate) struct LtxFormatSelection {
  /// Physical paths of loose files to format, without duplicates.
  pub files: Vec<PathBuf>,
  /// Descriptions of archived winning configs, which cannot be formatted in place.
  pub declined: Vec<String>,
}

impl LtxFormatSelection {
  /// Selects LTX files from paths or game installations.
  ///
  /// A path directly holding an fsgame file is an installation: its loose winning configs are selected and its archived
  /// ones declined. Any other path is a file or a directory to walk.
  ///
  /// # Errors
  ///
  /// Returns an error when a path does not exist or cannot be walked, or an installation's fsgame file cannot be read,
  /// decoded or parsed.
  pub(crate) fn select(paths: &[&PathBuf]) -> XrfResult<Self> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut declined: Vec<String> = Vec::new();
    let mut visited: HashSet<PathBuf> = HashSet::new();

    for path in paths {
      match LtxInstallation::mount(path)? {
        Some(search) => Self::select_installation(&search, &mut files, &mut declined, &mut visited)?,
        None => Self::select_path(path, &mut files, &mut visited)?,
      }
    }

    declined.sort();
    files.sort();

    Ok(Self { files, declined })
  }

  /// Returns whether the selection holds neither loose nor archived configs.
  #[cfg(test)]
  pub(crate) fn is_empty(&self) -> bool {
    self.files.is_empty() && self.declined.is_empty()
  }

  /// Selects an installation's winning loose configs and declines its archived ones.
  fn select_installation(
    search: &XraySearch,
    files: &mut Vec<PathBuf>,
    declined: &mut Vec<String>,
    visited: &mut HashSet<PathBuf>,
  ) -> XrfResult<()> {
    for location in search.list_assets(XrayAssetType::Ltx) {
      match location.get_container() {
        XrayAssetContainer::Directory { .. } => {
          if let Some(physical) = location.to_physical_path()
            && visited.insert(physical.clone())
          {
            files.push(physical);
          }
        }
        XrayAssetContainer::Archive { .. } => declined.push(Self::describe_declined(&location)),
      }
    }
    Ok(())
  }

  /// Adds one path: every `*.ltx` under a directory, or a named file regardless of its extension.
  fn select_path(path: &Path, files: &mut Vec<PathBuf>, visited: &mut HashSet<PathBuf>) -> XrfResult<()> {
    if path.is_dir() {
      for entry in WalkDir::new(path) {
        // A walk error without an io source, such as a filesystem loop, must fail cleanly.
        let entry: DirEntry = entry.map_err(|error| {
          let message: String = error.to_string();

          match error.into_io_error() {
            Some(io_error) => XrfError::from(io_error),
            None => XrfError::invalid(message),
          }
        })?;
        let entry_path: &Path = entry.path();

        if entry_path.is_file() && XrayExtension::Ltx.matches_path(entry_path) && visited.insert(entry_path.into()) {
          files.push(entry_path.into());
        }
      }

      return Ok(());
    }

    if !path.exists() {
      return Err(XrfError::not_found(format!(
        "Failed to format ltx, provided path does not exist: {}",
        format_path(path)
      )));
    }

    if visited.insert(path.to_path_buf()) {
      files.push(path.to_path_buf());
    }

    Ok(())
  }

  fn describe_declined(location: &XrayAsset) -> String {
    format!("{} in {}", location.get_logical_path(), location.format_container())
  }
}
