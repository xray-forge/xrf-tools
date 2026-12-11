use std::path::PathBuf;

use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// A texture a decompile writes, and where.
pub(crate) struct LevelSceneTextureWrite<'a> {
  pub(crate) texture: &'a LevelSceneTextureFile,
  pub(crate) path: PathBuf,
}
