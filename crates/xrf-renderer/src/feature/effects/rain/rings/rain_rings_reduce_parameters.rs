use xrf_renderer_core::{GraphTexture, PassParameters};

/// Bindings that reduce the rain's rings from their first level into the four after it.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct RainRingsReduceParameters {
  #[texture(d2, float)]
  pub rings_first: GraphTexture,
  #[storage_texture(d2, rgba16float, write)]
  pub rings_second: GraphTexture,
  #[storage_texture(d2, rgba16float, write)]
  pub rings_third: GraphTexture,
  #[storage_texture(d2, rgba16float, write)]
  pub rings_fourth: GraphTexture,
  #[storage_texture(d2, rgba16float, write)]
  pub rings_fifth: GraphTexture,
}
