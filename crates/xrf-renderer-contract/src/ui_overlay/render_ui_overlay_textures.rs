use crate::ui_overlay::render_ui_overlay_texture::RenderUiOverlayTexture;
use crate::ui_overlay::render_ui_overlay_texture_id::RenderUiOverlayTextureId;

/// Texture changes of a UI overlay, applied in order: pixel writes, then frees.
///
/// None may be skipped, since a glyph atlas grows region by region.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderUiOverlayTextures {
  pub set: Vec<RenderUiOverlayTexture>,
  pub free: Vec<RenderUiOverlayTextureId>,
}
