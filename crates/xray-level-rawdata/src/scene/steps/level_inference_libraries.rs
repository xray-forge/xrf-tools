use xray_gamemtl::GameMtlFile;
use xray_shaders::ShaderCompilerFile;

/// Two libraries from which surfaces are inferred.
pub(crate) struct LevelInferenceLibraries {
  pub(crate) game_materials: GameMtlFile,
  pub(crate) compiler_shaders: ShaderCompilerFile,
}
