use serde::Serialize;
use xray_shaders::ShaderCompilerShader;

/// One compiler shader.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveShaderCompilerShader {
  /// Name that surfaces declare, which the renderer's blender library uses too.
  pub name: String,
  /// Names of the set compiler flags.
  pub flags: Vec<String>,
  pub vertex_translucency: f32,
  pub vertex_ambient: f32,
  /// Lightmap texels per unit of length.
  pub lightmap_density: f32,
}

impl ArchiveShaderCompilerShader {
  /// Describes every shader of a library, in file order.
  pub fn of_all(shaders: &[ShaderCompilerShader]) -> Vec<Self> {
    shaders.iter().map(Self::of).collect()
  }

  /// Describes one compiler shader.
  fn of(shader: &ShaderCompilerShader) -> Self {
    Self {
      name: shader.name.clone(),
      flags: shader.get_named_flags().into_iter().map(ToOwned::to_owned).collect(),
      vertex_translucency: shader.vertex_translucency,
      vertex_ambient: shader.vertex_ambient,
      lightmap_density: shader.lightmap_density,
    }
  }
}
