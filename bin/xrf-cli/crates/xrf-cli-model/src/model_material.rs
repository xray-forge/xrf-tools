use xrf_vfs::{XrayAsset, XraySearch};

/// Textures that the materials of glTF files name.
pub(crate) struct ModelMaterial;

impl ModelMaterial {
  /// Extensions of a texture, the first that is there winning.
  const EXTENSIONS: [&'static str; 2] = ["dds", "png"];

  /// Finds the file of a texture. A name that makes no path has none.
  pub(crate) fn locate_texture(search: &XraySearch, texture: &str) -> Option<XrayAsset> {
    Self::EXTENSIONS
      .into_iter()
      .find_map(|it| search.find(&format!("textures\\{texture}.{it}")).ok().flatten())
  }
}
