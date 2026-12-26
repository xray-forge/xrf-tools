use serde::Deserialize;
use xrf_editor_core::content::ContentId;
use xrf_editor_core::session::SessionId;

/// Request for one image of an open draft.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentReadDraftImageRequest {
  pub session_id: SessionId,
  pub image_id: ContentId,
}
