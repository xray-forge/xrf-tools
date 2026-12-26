use crate::light::lightmap::atlas::lightmap_image_pair::LightmapImagePair;

/// Textures of every lightmap page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LightmapImages {
  /// Side of a page in texels.
  pub(crate) side: u32,
  /// Texture pairs in page order.
  pub(crate) pages: Vec<LightmapImagePair>,
}
