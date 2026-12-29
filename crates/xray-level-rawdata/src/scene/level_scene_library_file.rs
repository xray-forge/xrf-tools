use std::path::{Path, PathBuf};

use xray_object_rawdata::ProvenanceSidecar;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::provenance::level_scene_library_object::LevelSceneLibraryObject;
use crate::scene::level_scene_library_paths::LevelSceneLibraryPaths;
use crate::scene::level_scene_object_file::LevelSceneObjectFile;

/// Library object a decompiled scene places by reference, copied unchanged with its thumbnail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelSceneLibraryFile {
  /// Path under the objects root without the extension, the same as in the library.
  pub reference: String,
  pub object: Vec<u8>,
  pub thumbnail: Option<Vec<u8>>,
}

impl LevelSceneLibraryFile {
  /// Extension of the thumbnail the Level Editor lists an object by.
  pub const THUMBNAIL_EXTENSION: &'static str = "thm";

  /// Reads the library object at `path`, and its thumbnail where it has one.
  ///
  /// # Errors
  ///
  /// Returns an error when the object's file cannot be read.
  pub(crate) fn read_from_path(reference: &str, path: &Path) -> XrfResult<Self> {
    Ok(Self {
      reference: String::from(reference),
      object: xrf_fs::read(path)
        .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(path)), error.kind()))?,
      thumbnail: xrf_fs::read(path.with_extension(Self::THUMBNAIL_EXTENSION)).ok(),
    })
  }

  /// Returns the sidecar's record of the object.
  pub(crate) fn get_record(&self) -> LevelSceneLibraryObject {
    LevelSceneLibraryObject {
      reference: self.reference.clone(),
      digest: ProvenanceSidecar::get_digest_hex(&self.object),
    }
  }

  /// Returns the paths of the object and its thumbnail under `objects_root`.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`LevelSceneObjectFile::get_reference_path`].
  pub fn get_paths(&self, objects_root: &Path) -> XrfResult<LevelSceneLibraryPaths> {
    let object: PathBuf = LevelSceneObjectFile::get_reference_path(objects_root, &self.reference)?;

    Ok(LevelSceneLibraryPaths {
      thumbnail: object.with_extension(Self::THUMBNAIL_EXTENSION),
      object,
    })
  }
}
