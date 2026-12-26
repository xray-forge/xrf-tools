use serde::Deserialize;
use xrf_editor_core::session::SessionId;

/// Request for a pasted picture.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentReadPastedPictureRequest {
  pub session_id: SessionId,
}
