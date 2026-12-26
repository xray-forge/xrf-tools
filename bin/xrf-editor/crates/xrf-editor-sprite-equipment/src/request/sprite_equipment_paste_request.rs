use serde::Deserialize;
use xrf_editor_core::session::SessionId;

/// Request to paste the clipboard's picture over a slot.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentPasteRequest {
  /// Handle for the pasted picture.
  pub session_id: SessionId,
  /// Slot width in pixels. A picture of another size is fitted whole and centred.
  pub width: u32,
  pub height: u32,
}
