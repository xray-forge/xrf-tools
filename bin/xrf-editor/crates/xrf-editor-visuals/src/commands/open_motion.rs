use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_visual::{VisualMotionBake, VisualMotionPose};

use crate::model::{SelectedVisual, VisualModels};
use crate::pose::{PosedVisualMotion, VisualPoses};

/// Poses the open visual by one of its motions and returns the motion's description; baked on the pool.
///
/// The posed motion is a session of its own, `motion_id`.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "open_motion")]
pub(crate) async fn visuals_open_motion(
  session_id: SessionId,
  motion_id: SessionId,
  name: String,
  models: State<'_, VisualModels>,
  poses: State<'_, VisualPoses>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<VisualMotionBake>> {
  log::info!("Posing motion: {name}");

  let current: Arc<SessionSnapshot<SelectedVisual>> = models.require(session_id)?;

  // Refused before the pose is reserved, so a model with nothing to animate leaves no session behind.
  if current.model.motions.is_none() {
    return Err(String::from("The open visual carries no bind pose to animate"));
  }

  let assets: AssetMountState = AssetMountState::clone(&assets);
  // A failed bake drops its session, since the page forgets an open that failed.
  let opened: Arc<SessionSnapshot<PosedVisualMotion>> = poses
    .open_on_pool(&execution, motion_id, "Posing a visual's motion", move || {
      // The roots of the open are searched, so animation files are found where the model's own references were.
      let pose: VisualMotionPose = current
        .model
        .motions
        .as_ref()
        .ok_or_else(|| String::from("The open visual carries no bind pose to animate"))?
        .bake_named(
          &assets.search(&current.description.roots)?,
          &current.description.dependencies,
          &name,
        )?;

      Ok(PosedVisualMotion {
        model: session_id,
        pose: Arc::new(pose),
      })
    })
    .await?;

  Ok(opened.map(|posed| posed.pose.description.clone()))
}
