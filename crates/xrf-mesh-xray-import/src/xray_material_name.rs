use std::fmt;

use xray_ogf::OgfTextureChunk;

/// Texture and shader of an X-Ray surface, which together name its material: `wpn\wpn_ak74\models.model`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XrayMaterialName {
  /// Logical path of the texture without an extension, or empty.
  pub texture: String,
  /// Name of the shader, such as `models\model`, or empty.
  pub shader: String,
}

impl From<&OgfTextureChunk> for XrayMaterialName {
  fn from(chunk: &OgfTextureChunk) -> Self {
    Self {
      texture: chunk.texture_name.clone(),
      shader: chunk.shader_name.clone(),
    }
  }
}

/// Takes a material's name apart. One without a backslash is all texture.
impl From<&str> for XrayMaterialName {
  fn from(name: &str) -> Self {
    let (texture, shader) = name.rsplit_once('\\').unwrap_or((name, ""));

    Self {
      texture: texture.to_owned(),
      shader: shader.replace('.', "\\"),
    }
  }
}

/// Writes the material's name, with dots for the shader's backslashes, so its last backslash ends the texture.
impl fmt::Display for XrayMaterialName {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}\\{}", self.texture, self.shader.replace('\\', "."))
  }
}
