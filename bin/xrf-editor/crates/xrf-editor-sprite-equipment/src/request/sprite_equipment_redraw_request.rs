use serde::Deserialize;
use xrf_editor_core::session::SessionId;

/// Which item of which draft to draw again.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentRedrawRequest {
  /// The handle the draft with the item drawn again is held under.
  pub session_id: SessionId,
  /// The draft it is drawn again in, which stays as it was.
  pub draft_id: SessionId,
  /// The section declaring the item.
  pub section: String,
}
