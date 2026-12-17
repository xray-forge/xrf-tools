use serde::Deserialize;
use xrf_collections::HashMap;
use xrf_editor_core::session::SessionId;
use xrf_icon_renderer::IconRenderConfig;

/// Which items of which draft to draw again, and how.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentRedrawRequest {
  /// The handle the draft with the item drawn again is held under.
  pub session_id: SessionId,
  /// The draft it is drawn again in, which stays as it was.
  pub draft_id: SessionId,
  /// The sections declaring the items.
  pub sections: Vec<String>,
  /// How items not yet saved are drawn, by section, in place of their configs.
  pub unsaved: HashMap<String, IconRenderConfig>,
}
