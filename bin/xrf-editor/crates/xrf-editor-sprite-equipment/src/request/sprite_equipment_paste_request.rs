use serde::Deserialize;
use xrf_editor_core::session::SessionId;

/// The clipboard's picture held as a slot's, fitted to its pixels.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentPasteRequest {
  /// The id the picture is held by.
  pub session_id: SessionId,
  /// Pixels of the slot it is pasted over, which it is fitted to whole and centred where its size is another.
  pub width: u32,
  pub height: u32,
}
