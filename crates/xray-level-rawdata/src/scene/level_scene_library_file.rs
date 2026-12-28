use std::path::{Path, PathBuf};

use xrf_error::XrfResult;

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
