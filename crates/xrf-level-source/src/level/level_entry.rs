use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_level::{LevelFile, LevelGeomFile};
use xrf_vfs::{XrayDirectoryListing, XrayLogicalPath, XraySearch};

use crate::level::LevelSource;

/// Compiled level the roots hold, as a picker lists it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelEntry {
  /// Level name, its directory under `levels`.
  pub name: String,
  /// Engine identity used to open the level.
  pub logical_path: String,
  /// Whether `level.geom` exists beside the bundle; without it the level draws nothing.
  pub has_geometry: bool,
}

impl LevelEntry {
  /// Lists every compiled level `search` reaches: each `levels` directory holding a bundle, loose or archived.
  ///
  /// # Errors
  ///
  /// Returns an error when `levels` cannot be listed.
  pub fn list(search: &XraySearch) -> XrfResult<Vec<Self>> {
    let failed = |error: XrfError| XrfError::new_invalid_error(format!("Failed to list levels: {error}"));
    let levels: XrayLogicalPath = XrayLogicalPath::new(LevelSource::LEVELS_DIRECTORY).map_err(failed)?;
    let listing: XrayDirectoryListing = search.list_children(levels.as_str()).map_err(failed)?;

    Ok(
      listing
        .directories
        .into_iter()
        .filter_map(|name| {
          let logical_path: XrayLogicalPath = levels.join(&name).ok()?;

          Self::is_present(search, &logical_path, LevelFile::FILE_NAME).then(|| Self {
            // A level shipping no render geometry draws nothing, which is worth saying in the list rather than on open.
            has_geometry: Self::is_present(search, &logical_path, LevelGeomFile::FILE_NAME),
            logical_path: logical_path.as_str().to_owned(),
            name,
          })
        })
        .collect(),
    )
  }

  /// Returns whether a level file exists, treating unreadable paths as absent.
  fn is_present(search: &XraySearch, logical_path: &XrayLogicalPath, file: &str) -> bool {
    logical_path
      .join(file)
      .and_then(|path| search.find(path.as_str()))
      .is_ok_and(|found| found.is_some())
  }
}
