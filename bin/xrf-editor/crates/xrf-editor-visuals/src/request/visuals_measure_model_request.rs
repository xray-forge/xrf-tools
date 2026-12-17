use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;

/// How the open model to measure stands: in a frame of a motion posed for it, or as bound, less the bones hidden.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualsMeasureModelRequest {
  pub session_id: SessionId,
  /// The posed motion's opening, or none for the bind pose.
  pub motion_id: Option<SessionId>,
  pub frame: u32,
  /// Bones collapsed to nothing, by index, each one's descendants among them.
  pub hidden_bones: Vec<u32>,
}
