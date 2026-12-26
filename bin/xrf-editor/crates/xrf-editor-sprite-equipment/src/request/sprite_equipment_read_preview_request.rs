use serde::Deserialize;
use xrf_editor_core::session::SessionId;

/// Request for the picture of an open sheet.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentReadPreviewRequest {
  pub session_id: SessionId,
}
