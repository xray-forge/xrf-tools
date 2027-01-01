use xrf_renderer_core::{GraphTexture, PassParameters};

/// Input of a tile's restore in the light shadow atlas: the static atlas, whose same tile holds the still casters.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct ShadowTileRestoreParameters {
  #[texture(d2, depth)]
  pub static_atlas: GraphTexture,
}
