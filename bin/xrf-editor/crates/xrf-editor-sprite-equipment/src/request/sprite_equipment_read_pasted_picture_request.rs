use serde::Deserialize;
use xrf_editor_core::session::SessionId;

/// Which pasted picture to read.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentReadPastedPictureRequest {
  pub session_id: SessionId,
}
