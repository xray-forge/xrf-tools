use std::ops::Range;

use xrf_renderer_contract::{RenderRect, RenderUiOverlayTextureId};

/// Uploaded UI overlay mesh: clip, texture, and index and vertex ranges in the UI overlay buffers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UiOverlayDraw {
  pub clip: RenderRect,
  pub texture: RenderUiOverlayTextureId,
  pub indices: Range<u32>,
  pub base_vertex: i32,
}
