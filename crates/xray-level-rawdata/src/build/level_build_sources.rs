use xray_gamemtl::GameMtlFile;
use xray_shaders::ShaderLibraryFile;
use xrf_fs::FileSource;

use crate::build::level_build_impostor_limit::LevelBuildImpostorLimit;
use crate::scene::level_scene_decompile::LevelSceneDecompile;

/// Inputs of a build besides the scene; objects and textures are read by name, only as needed.
#[derive(Clone, Copy)]
pub struct LevelBuildSources<'a> {
  /// Objects the scene places (`$objects$`), by reference; `None` when [`Self::held`] has them all.
  pub objects: Option<&'a dyn FileSource>,
  pub game_materials: &'a GameMtlFile,
  pub textures: Option<&'a dyn FileSource>,
  /// `shaders.xr`; `None` leaves the breakable surfaces' engine shaders unchecked.
  pub shaders: Option<&'a ShaderLibraryFile>,
  pub impostor_limit: LevelBuildImpostorLimit,
  /// Decompile the scene came from, when it was not written; its objects and impostor strips win over any root, and its
  /// detail textures replace only missing ones.
  pub held: Option<&'a LevelSceneDecompile>,
}
