use crate::ui_overlay::render_ui_overlay_texture_id::RenderUiOverlayTextureId;

/// Pixels of a UI overlay texture, either a whole new one or a region of an existing one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderUiOverlayTexture {
  pub id: RenderUiOverlayTextureId,
  /// Top left corner of the region, or `None` to create a new texture of the pixels' size.
  pub origin: Option<[u32; 2]>,
  pub width: u32,
  pub height: u32,
  /// Display-encoded RGBA with premultiplied alpha, 8 bits a channel, row by row.
  pub pixels: Vec<u8>,
  /// Whether it is sampled with nearest filtering instead of linear.
  pub is_nearest: bool,
}
