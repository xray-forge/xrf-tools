use std::path::PathBuf;

use xrf_fs::HostDestination;

use crate::scene::level_scene_library_paths::LevelSceneLibraryPaths;
use crate::scene::level_scene_texture_write::LevelSceneTextureWrite;

/// Paths of a decompile's write, each checked against its root's link policy before anything is written or removed.
pub(crate) struct LevelSceneWrite<'a> {
  pub(crate) level_path: PathBuf,
  pub(crate) scene_root: HostDestination,
  pub(crate) objects_root: HostDestination,
  pub(crate) textures_root: HostDestination,
  /// Main file, sidecar and parts of the scene.
  pub(crate) scene: Vec<PathBuf>,
  pub(crate) objects: Vec<PathBuf>,
  /// Library copies and their thumbnails.
  pub(crate) library: Vec<LevelSceneLibraryPaths>,
  pub(crate) textures: Vec<LevelSceneTextureWrite<'a>>,
}
