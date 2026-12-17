use xrf_renderer_contract::{RenderRect, RenderViewportId};

/// A viewport a window draws this frame: its whole rectangle, which its camera and targets are sized by, and the part
/// of it the window shows, which its picture is cropped to.
#[derive(Clone, Copy)]
pub(crate) struct WindowViewport {
  pub id: RenderViewportId,
  pub rect: RenderRect,
  pub shown: RenderRect,
}
