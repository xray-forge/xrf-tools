use xrf_renderer_core::{GraphTexture, PassParameters};

/// Bindings that reduce a rain shadow map into its pyramid's first level.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct CoverPyramidDepthParameters {
  #[texture(d2, depth)]
  pub source_depth: GraphTexture,
  #[binding(3)]
  #[storage_texture(d2, rg32float, write)]
  pub cover_level: GraphTexture,
}
