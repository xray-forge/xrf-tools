use xray_level::{BuildPrjMaterial, BuildPrjShader, BuildPrjTexture};

/// Tables of a build as `build.prj` stores them.
pub(crate) struct LevelBuildTableRecords {
  pub(crate) materials: Vec<BuildPrjMaterial>,
  pub(crate) render_shaders: Vec<BuildPrjShader>,
  pub(crate) compiler_shaders: Vec<BuildPrjShader>,
  pub(crate) textures: Vec<BuildPrjTexture>,
}
