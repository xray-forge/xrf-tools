use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_math::Sphere;

use crate::model::VisualModels;
use crate::pose::{PosedVisualMotion, VisualPoses};
use crate::request::VisualsMeasureModelRequest;

/// Measures the bounding sphere of the open model as it stands, in renderer space; null when every part is hidden.
///
/// It is measured on the pool.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "measure_model")]
pub(crate) async fn visuals_measure_model(
  models: State<'_, VisualModels>,
  poses: State<'_, VisualPoses>,
  execution: State<'_, ExecutionState>,
  request: VisualsMeasureModelRequest,
) -> TauriResult<SessionSnapshot<Option<Sphere>>> {
  let VisualsMeasureModelRequest {
    session_id,
    motion_id,
    frame,
    hidden_bones,
  } = request;
  let posed: Option<Arc<SessionSnapshot<PosedVisualMotion>>> = motion_id
    .map(|motion_id: SessionId| poses.require(motion_id))
    .transpose()?;

  models
    .read_on_pool(&execution, session_id, "Measuring a visual", move |current| {
      Ok(current.measure(posed.as_deref().map(|posed| (&**posed, frame)), &hidden_bones))
    })
    .await
}
