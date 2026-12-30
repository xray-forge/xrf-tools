//! Files of one compiled level, read the same way loose or archived.

use std::path::{Path, PathBuf};

use xray_level::{LevelFile, LevelFileSource};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_vfs::XraySearch;

/// Directory that holds an installation's levels.
const LEVELS_DIRECTORY: &str = "levels";

/// Source of one compiled level's files.
pub(crate) enum LevelAssets {
  /// Level directory on the host filesystem.
  Directory(PathBuf),
  /// Level of mounted roots, read by the engine paths `levels\<name>\<file>`.
  Asset { search: XraySearch, name: String },
}

impl LevelAssets {
  /// Opens a level directory on the host filesystem.
  pub(crate) fn open_directory(path: &Path) -> Self {
    Self::Directory(path.to_path_buf())
  }

  /// Opens a level of mounted roots by its name.
  ///
  /// # Errors
  ///
  /// Returns an error when the level holds no `level` file, since a directory of only lightmaps is not a level.
  pub(crate) fn open_asset(search: XraySearch, name: &str) -> XrfResult<Self> {
    let assets: Self = Self::Asset {
      name: name.to_owned(),
      search,
    };
    let bundle: String = assets.describe_file(LevelFile::FILE_NAME);

    // Found without reading it: an archived bundle is the largest file a level ships, and its reader reads it next.
    if let Self::Asset { search, .. } = &assets
      && search.find(&bundle)?.is_none()
    {
      return Err(XrfError::not_found(format!(
        "Level '{name}' was not found in the mounted roots, which hold no '{bundle}' for it"
      )));
    }

    Ok(assets)
  }

  /// Reads one of the level's files, or returns `None` when the level ships without it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file exists and cannot be read.
  pub(crate) fn read(&self, file: &str) -> XrfResult<Option<Vec<u8>>> {
    match self {
      Self::Directory(path) => {
        let path: PathBuf = path.join(file);

        if !path.is_file() {
          return Ok(None);
        }

        Ok(Some(xrf_fs::read(&path).map_err(|error| {
          XrfError::io(
            format!("Level file was not read: {}, error: {error}", format_path(&path)),
            error.kind(),
          )
        })?))
      }
      Self::Asset { search, .. } => match search.find(&self.describe_file(file))? {
        Some(asset) => Ok(Some(search.read_asset(&asset)?)),
        None => Ok(None),
      },
    }
  }

  /// Returns the level's path, as reports name it.
  pub(crate) fn describe(&self) -> String {
    match self {
      Self::Directory(path) => format_path(path).to_string(),
      Self::Asset { name, .. } => format!("{LEVELS_DIRECTORY}\\{name}"),
    }
  }

  /// Returns the path of one of the level's files, in the form of [`Self::describe`].
  pub(crate) fn describe_file(&self, file: &str) -> String {
    match self {
      Self::Directory(path) => format_path(&path.join(file)).to_string(),
      Self::Asset { name, .. } => format!("{LEVELS_DIRECTORY}\\{name}\\{file}"),
    }
  }

  /// Lists the names of every level the mounted roots hold, sorted.
  ///
  /// # Errors
  ///
  /// Returns an error when the levels directory cannot be listed.
  pub(crate) fn list_names(search: &XraySearch) -> XrfResult<Vec<String>> {
    let mut names: Vec<String> = Vec::new();

    for child in search.list_children(LEVELS_DIRECTORY)?.directories {
      if search
        .find(&format!("{LEVELS_DIRECTORY}\\{child}\\{}", LevelFile::FILE_NAME))?
        .is_some()
      {
        names.push(child);
      }
    }

    names.sort();

    Ok(names)
  }
}

impl LevelFileSource for LevelAssets {
  fn read(&self, name: &str) -> XrfResult<Option<Vec<u8>>> {
    Self::read(self, name)
  }

  fn describe(&self, name: &str) -> String {
    self.describe_file(name)
  }
}
