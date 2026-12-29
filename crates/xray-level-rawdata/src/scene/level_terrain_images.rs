use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::scene::level_scene_listing::LevelSceneListing;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// Terrain images of a level's directory, `terrain/terrain_<name>.dds`.
///
/// A shipped game has a terrain's image only there, as the texture's light map: its colour is the image's, and its alpha
/// the light, which a compile bakes again. A compile looks for the image among the textures.
pub(crate) struct LevelTerrainImages;

impl LevelTerrainImages {
  const LISTING: LevelSceneListing = LevelSceneListing {
    directory: "terrain",
    takes: Self::is_image,
  };

  /// End of the name of a map that holds only light, beside the image of the same name.
  const LIGHT_SUFFIX: &'static str = "_lm";

  /// Reads the images of the directory `level` as the textures that they stand in for; empty where it has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be listed, or an image cannot be read.
  pub(crate) fn read_from_directory(level: &Path) -> XrfResult<Vec<LevelSceneTextureFile>> {
    Self::LISTING
      .list(level)?
      .into_iter()
      .map(|name| {
        let path: PathBuf = level.join(&name);
        let bytes: Vec<u8> = xrf_fs::read(&path)
          .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(&path)), error.kind()))?;

        Ok(LevelSceneTextureFile {
          name: Self::get_stem(&name).unwrap_or(&name).replace('/', "\\"),
          bytes,
          is_stand_in: true,
        })
      })
      .collect()
  }

  fn is_image(name: &str) -> bool {
    Self::get_stem(name).is_some_and(|stem| !stem.to_ascii_lowercase().ends_with(Self::LIGHT_SUFFIX))
  }

  /// Returns `name` without the extension of a texture, or `None` for another file.
  fn get_stem(name: &str) -> Option<&str> {
    let (stem, extension) = name.rsplit_once('.')?;

    extension
      .eq_ignore_ascii_case(LevelSceneTextureFile::EXTENSION)
      .then_some(stem)
  }
}
