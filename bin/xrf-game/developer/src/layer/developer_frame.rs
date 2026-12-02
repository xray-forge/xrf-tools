use xrf_renderer::{RenderLayer, RenderLayerTextures};

/// One developer layer frame for the renderer: texture changes, applied first and never skipped, and the layer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeveloperFrame {
  pub textures: RenderLayerTextures,
  pub layer: RenderLayer,
}
