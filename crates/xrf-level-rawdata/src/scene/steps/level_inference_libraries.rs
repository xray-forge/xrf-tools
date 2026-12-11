use xrf_gamemtl::GameMtlFile;
use xrf_shaders::ShaderCompilerFile;

/// The two libraries a level's surfaces are inferred from, beside an object library's pairings.
pub(crate) struct LevelInferenceLibraries {
  pub(crate) game_materials: GameMtlFile,
  pub(crate) compiler_shaders: ShaderCompilerFile,
}
