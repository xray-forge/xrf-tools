use crate::contract::ui_overlay::render_ui_overlay_texture::RenderUiOverlayTexture;
use crate::contract::ui_overlay::render_ui_overlay_texture_id::RenderUiOverlayTextureId;

/// UI overlay texture changes in order: pixel writes, then frees. Unlike a UI overlay, each is applied in order rather
/// than replaced, since a glyph atlas grows by building on earlier regions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderUiOverlayTextures {
  pub set: Vec<RenderUiOverlayTexture>,
  pub free: Vec<RenderUiOverlayTextureId>,
}
