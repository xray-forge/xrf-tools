use std::collections::HashMap;

use crate::contract::ui_overlay::render_ui_overlay_texture_id::RenderUiOverlayTextureId;
use crate::viewport::ui_overlay::ui_overlay_draw::UiOverlayDraw;
use crate::viewport::ui_overlay::ui_overlay_texture::UiOverlayTexture;

/// GPU state of a viewport UI overlay, rebuilt from its CPU side after GPU loss: textures, mesh buffers and mesh
/// ranges.
#[derive(Default)]
pub(crate) struct UiOverlayGpu {
  pub textures: HashMap<RenderUiOverlayTextureId, UiOverlayTexture>,
  pub vertices: Option<wgpu::Buffer>,
  pub indices: Option<wgpu::Buffer>,
  /// Uploaded meshes in order.
  pub draws: Vec<UiOverlayDraw>,
}
