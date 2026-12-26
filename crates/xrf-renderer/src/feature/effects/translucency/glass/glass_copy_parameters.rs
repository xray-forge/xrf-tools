use xrf_renderer_core::{GraphTexture, PassParameters};

/// Bindings of the glass copy: the frame before the glass, and the copy the glass refracts.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct GlassCopyParameters {
  #[texture(d2, float)]
  pub scene: GraphTexture,
  #[storage_texture(d2, rgba16float, write)]
  pub copied: GraphTexture,
}
