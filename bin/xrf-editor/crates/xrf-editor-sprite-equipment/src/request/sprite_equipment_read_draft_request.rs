use serde::Deserialize;
use xrf_editor_core::session::SessionId;

/// Which held draft to read the picture of.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentReadDraftRequest {
  pub session_id: SessionId,
}
