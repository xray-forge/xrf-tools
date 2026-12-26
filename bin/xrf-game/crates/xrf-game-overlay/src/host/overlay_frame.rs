use xrf_renderer_contract::{RenderUiOverlay, RenderUiOverlayTextures};

/// Overlay frame for the renderer: texture changes, which apply first and must never be skipped, and the UI overlay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverlayFrame {
  pub textures: RenderUiOverlayTextures,
  pub ui_overlay: RenderUiOverlay,
}
