use serde::Serialize;
use xray_ogf::OgfTextureChunk;

/// Texture and shader of a visual or of one of its children.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OgfMaterialReport {
  shader: String,
  texture: String,
}

impl OgfMaterialReport {
  pub(crate) fn new(texture: &OgfTextureChunk) -> Self {
    Self {
      shader: texture.shader_name.clone(),
      texture: texture.texture_name.clone(),
    }
  }
}
