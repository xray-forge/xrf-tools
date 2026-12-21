use serde::Deserialize;
use xrf_editor_core::content::ContentId;
use xrf_editor_core::session::SessionId;

/// Which image of which held draft to read.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentReadDraftImageRequest {
  pub session_id: SessionId,
  pub image_id: ContentId,
}
