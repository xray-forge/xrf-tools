use serde::Deserialize;
use uuid::Uuid;
use xrf_editor_core::session::SessionId;

/// Which image of which held draft to read.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentReadDraftImageRequest {
  pub session_id: SessionId,
  pub image_id: Uuid,
}
