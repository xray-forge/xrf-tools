use std::path::PathBuf;

use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// Texture to write, and its path.
pub(crate) struct LevelSceneTextureWrite<'a> {
  pub(crate) texture: &'a LevelSceneTextureFile,
  pub(crate) path: PathBuf,
}
