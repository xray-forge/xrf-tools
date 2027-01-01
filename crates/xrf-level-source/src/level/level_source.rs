use std::fmt::Display;
use std::path::Path;

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_material_xray_import::XrayTextureScope;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XrayRootProbe, XraySearch};

/// Location a compiled level is read from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LevelSource {
  /// Compiled level directory on disk.
  Directory { path: String },
  /// Level in the mounted roots, by engine identity.
  Asset { logical_path: String },
}

impl LevelSource {
  /// Directory that holds an installation's levels.
  pub const LEVELS_DIRECTORY: &'static str = "levels";

  /// Returns the address as given, for messages and logs.
  pub fn get_label(&self) -> &str {
    match self {
      Self::Directory { path } => path,
      Self::Asset { logical_path } => logical_path,
    }
  }

  /// Returns the level's filesystem path when its source provides one.
  pub fn get_physical_path(&self) -> Option<&Path> {
    match self {
      Self::Directory { path } => Some(Path::new(path)),
      Self::Asset { .. } => None,
    }
  }

  /// Returns the level's engine identity: the path a directory's implied root gives it, or the asset's logical path.
  pub fn get_logical_directory(&self) -> Option<XrayLogicalPath> {
    match self {
      Self::Asset { logical_path } => XrayLogicalPath::new(logical_path).ok(),
      Self::Directory { path } => XrayRootProbe::implied_logical_path(path).or_else(|| {
        Path::new(path)
          .file_name()
          .and_then(|name| name.to_str())
          .and_then(|name| {
            XrayLogicalPath::new(Self::LEVELS_DIRECTORY)
              .and_then(|levels| levels.join(name))
              .ok()
          })
      }),
    }
  }

  /// Returns the scope surface textures are searched in: beside the level (`$level$`), then the shared tree. A level
  /// without an engine identity uses only the shared tree.
  pub fn get_texture_scope(&self) -> XrayTextureScope {
    self
      .get_logical_directory()
      .map_or_else(XrayTextureScope::shared, XrayTextureScope::of_level)
  }

  /// Returns the level name, the last component of its engine identity, as the game graph knows it.
  pub fn get_name(&self) -> Option<String> {
    self.get_logical_directory().map(|path| path.file_name().to_owned())
  }

  /// Returns the level name for reading its share of game-wide files, such as the spawn.
  ///
  /// # Errors
  ///
  /// Returns an error when the level has no engine identity.
  pub fn require_name(&self) -> XrfResult<String> {
    self
      .get_name()
      .ok_or_else(|| XrfError::not_found(format!("Level {} has no name the game knows it by", self.get_label())))
  }

  /// Reads a level file from disk or the mounted roots.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is refused, unreadable or missing.
  pub fn read_file(&self, search: &XraySearch, file: &str) -> XrfResult<Vec<u8>> {
    self
      .read_optional_file(search, file)?
      .ok_or_else(|| XrfError::not_found(format!("Level '{}' has no '{file}'", self.get_label())))
  }

  /// Reads a large level file as [`Self::read_file`] does, decoding it on every worker of the current Rayon pool. The
  /// lock rule of [`XraySearch::read_asset_parallel`] applies.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_file`] does.
  pub(crate) fn read_file_parallel(&self, search: &XraySearch, file: &str) -> XrfResult<Vec<u8>> {
    self
      .read_found_file(search, file, XraySearch::read_asset_parallel)?
      .ok_or_else(|| XrfError::not_found(format!("Level '{}' has no '{file}'", self.get_label())))
  }

  /// Reads a level file through `search`; `None` only when it is missing.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is refused or unreadable.
  pub fn read_optional_file(&self, search: &XraySearch, file: &str) -> XrfResult<Option<Vec<u8>>> {
    self.read_found_file(search, file, XraySearch::read_asset)
  }

  /// Finds a level file through `search` and reads it with `read`; `None` only when it is missing.
  fn read_found_file(
    &self,
    search: &XraySearch,
    file: &str,
    read: impl FnOnce(&XraySearch, &XrayAsset) -> XrfResult<Vec<u8>>,
  ) -> XrfResult<Option<Vec<u8>>> {
    let logical_path: XrayLogicalPath = self.to_file_logical_path(file)?;
    let found: Option<XrayAsset> = search
      .find(logical_path.as_str())
      .map_err(|error| XrfError::invalid(format!("Rejected level file '{logical_path}': {error}")))?;

    found
      .map(|asset| read(search, &asset))
      .transpose()
      .map_err(|error| XrfError::invalid(format!("Failed to read level file '{logical_path}': {error}")))
  }

  /// Returns a level file's engine identity.
  ///
  /// A directory level uses its implied root's logical path, so its reads are recorded like an archived level's.
  ///
  /// # Errors
  ///
  /// Returns an error for a name that leaves the level directory (a root, a drive, `.` or `..`), or a directory under
  /// no mountable root.
  pub fn to_file_logical_path(&self, file: &str) -> XrfResult<XrayLogicalPath> {
    let directory: XrayLogicalPath = match self {
      Self::Asset { logical_path } => XrayLogicalPath::new(logical_path)
        .map_err(|error| XrfError::invalid(format!("Rejected level '{logical_path}': {error}")))?,
      Self::Directory { path } => XrayRootProbe::implied_logical_path(path).ok_or_else(|| {
        XrfError::invalid(format!(
          "Level directory '{path}' lies under no game data root, so no search of its roots reaches it"
        ))
      })?,
    };

    if file.is_empty() {
      return Err(XrfError::invalid(format!(
        "Rejected a level file of '{directory}' named by nothing"
      )));
    }

    directory.join(file).map_err(|error| {
      XrfError::invalid(format!(
        "Rejected level file '{file}' of '{directory}': it names no file inside the level: {error}"
      ))
    })
  }

  /// Creates the error for a level file that was read but could not be parsed.
  pub fn create_read_error(&self, file: &str, error: &impl Display) -> XrfError {
    XrfError::invalid(format!(
      "Failed to read '{file}' of level '{}': {error}",
      self.get_label()
    ))
  }
}
