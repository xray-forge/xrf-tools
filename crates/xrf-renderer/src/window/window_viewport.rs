use xrf_renderer_contract::{RenderRect, RenderViewportId};

/// Viewport drawn in a window this frame: its whole rectangle, which sizes its camera and targets, and the visible part
/// its picture is cropped to.
#[derive(Clone, Copy)]
pub(crate) struct WindowViewport {
  pub id: RenderViewportId,
  pub rect: RenderRect,
  pub shown: RenderRect,
}
