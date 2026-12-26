use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;

/// Request to measure the open model in a posed frame or its bind pose, without the hidden bones.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualsMeasureModelRequest {
  pub session_id: SessionId,
  /// Session of the posed motion, or null for the bind pose.
  pub motion_id: Option<SessionId>,
  pub frame: u32,
  /// Indices of the hidden bones, their descendants included.
  pub hidden_bones: Vec<u32>,
}
