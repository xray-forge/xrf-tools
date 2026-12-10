use xrf_renderer_contract::{RenderUiOverlay, RenderUiOverlayTextures};

/// One developer layer frame for the renderer: texture changes, applied first and never skipped, and the UI overlay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeveloperFrame {
  pub textures: RenderUiOverlayTextures,
  pub ui_overlay: RenderUiOverlay,
}
