use xrf_fs::FileSource;
use xrf_gamemtl::GameMtlFile;
use xrf_shaders::ShaderLibraryFile;

use crate::build::level_build_impostor_limit::LevelBuildImpostorLimit;
use crate::scene::level_scene_decompile::LevelSceneDecompile;

/// What a build reads besides the scene: the objects (`$objects$`), the game material library, the textures
/// (`$game_textures$`), which details and impostors need, and the engine shader library, which breakable surfaces are
/// checked against. Objects and textures are read by name as the build needs each, so a caller handing them over its
/// own tree knows which it read.
#[derive(Clone, Copy)]
pub struct LevelBuildSources<'a> {
  /// The objects the scene places, by their references; none for a scene holding its own ([`Self::held`]).
  pub objects: Option<&'a dyn FileSource>,
  pub game_materials: &'a GameMtlFile,
  pub textures: Option<&'a dyn FileSource>,
  /// `shaders.xr`; none leaves breakable surfaces' engine shaders unchecked.
  pub shaders: Option<&'a ShaderLibraryFile>,
  pub impostor_limit: LevelBuildImpostorLimit,
  /// The decompile the scene came from, when built without being written: its objects and textures win over any root.
  pub held: Option<&'a LevelSceneDecompile>,
}
