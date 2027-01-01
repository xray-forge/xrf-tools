use crate::model::static_vertex::StaticVertex;

/// Model that grows in a level's grass: a tuft standing on the origin, with `y` up.
#[derive(Clone, Debug, Default)]
pub struct RenderGrassModel {
  /// Texture, read through [`crate::RenderAssetSource::read_texture`] by this name.
  pub texture: String,
  /// Alpha, in `[0, 1]`, below which a texel is not drawn.
  pub cutoff: f32,
  /// Whether the wind moves it.
  pub is_waving: bool,
  /// Smallest and largest scale it is planted at.
  pub min_scale: f32,
  pub max_scale: f32,
  pub vertices: Vec<StaticVertex>,
  /// Triangle list into [`Self::vertices`].
  pub indices: Vec<u32>,
}
