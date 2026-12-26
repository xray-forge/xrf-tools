use std::path::Path;

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::{XrayRoots, XraySearch};

use crate::assets::AssetMountState;

/// Source of a document: a file on disk, read without a mount, or an asset of the roots, loose or archived.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum AssetSource {
  /// File on disk, named by its filesystem path.
  File { path: String },
  /// Asset of the roots, named by its logical path such as `meshes\actors\stalker.ogf`.
  Asset { logical_path: String },
}

impl AssetSource {
  /// Returns the path or logical path as given, for the screen and the log.
  pub fn label(&self) -> &str {
    match self {
      Self::File { path } => path,
      Self::Asset { logical_path } => logical_path,
    }
  }

  /// Returns the filesystem path of a file, or `None` for an asset.
  pub fn physical_path(&self) -> Option<&Path> {
    match self {
      Self::File { path } => Some(Path::new(path)),
      Self::Asset { .. } => None,
    }
  }

  /// Reads the source's bytes, a file from disk or an asset through `search`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or the asset is not found or cannot be read.
  pub fn read(&self, search: &XraySearch) -> XrfResult<Vec<u8>> {
    match self {
      Self::File { path } => Ok(xrf_fs::read(path)?),
      Self::Asset { logical_path } => search.read(logical_path),
    }
  }

  /// Reads the source's bytes, mounting and searching `roots` only for an asset.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, the roots cannot be mounted, or the asset is not found or cannot be
  /// read.
  pub fn read_in(&self, assets: &AssetMountState, roots: &XrayRoots) -> XrfResult<Vec<u8>> {
    match self {
      Self::File { path } => Ok(xrf_fs::read(path)?),
      Self::Asset { logical_path } => assets.search(roots).map_err(XrfError::invalid)?.read(logical_path),
    }
  }
}
