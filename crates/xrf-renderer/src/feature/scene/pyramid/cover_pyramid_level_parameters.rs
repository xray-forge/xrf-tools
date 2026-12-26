use xrf_renderer_core::{GraphTexture, PassParameters};

/// Bindings that reduce one level of a rain shadow map's pyramid into the next.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct CoverPyramidLevelParameters {
  #[binding(3)]
  #[storage_texture(d2, rg32float, write)]
  pub cover_level: GraphTexture,
  #[texture(d2, unfilterable)]
  pub cover_source: GraphTexture,
}
