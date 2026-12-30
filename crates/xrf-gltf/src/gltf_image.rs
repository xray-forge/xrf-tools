use crate::gltf_image_source::GltfImageSource;

/// Image of a glTF document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GltfImage<'a> {
  /// Place in the document's list of images.
  pub index: usize,
  pub source: GltfImageSource<'a>,
  /// Names of the materials whose base colour it is, sorted.
  pub materials: Vec<&'a str>,
}
