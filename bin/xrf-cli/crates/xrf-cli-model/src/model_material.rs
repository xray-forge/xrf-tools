use xrf_vfs::{XrayAsset, XraySearch};

/// Names of the materials in glTF files.
///
/// A material is named by its texture and its shader, `wpn\wpn_ak74\models.model`.
pub(crate) struct ModelMaterial;

impl ModelMaterial {
  /// Extensions of a texture, the first that is there winning.
  const EXTENSIONS: [&'static str; 2] = ["dds", "png"];

  /// Returns the texture that a material's name starts with, or `None` when it names none.
  pub(crate) fn find_texture(name: &str) -> Option<&str> {
    name
      .rsplit_once('\\')
      .filter(|(texture, shader)| !texture.is_empty() && !shader.is_empty())
      .map(|(texture, _)| texture)
  }

  /// Finds the file of a texture. A name that makes no path has none.
  pub(crate) fn locate_texture(search: &XraySearch, texture: &str) -> Option<XrayAsset> {
    Self::EXTENSIONS
      .into_iter()
      .find_map(|it| search.find(&format!("textures\\{texture}.{it}")).ok().flatten())
  }
}
