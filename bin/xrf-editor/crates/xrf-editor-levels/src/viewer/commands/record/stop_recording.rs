use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_render::WorldState;

use crate::viewer::recording::{LevelRecordings, RecordingOutcome};

/// Stops the recording, finishes its video and returns a summary; one that already ended by itself is finished too. The
/// heard camera follows focus again.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "stop_recording")]
pub(crate) async fn levels_stop_recording(
  world: State<'_, WorldState>,
  execution: State<'_, ExecutionState>,
  recordings: State<'_, LevelRecordings>,
) -> TauriResult<RecordingOutcome> {
  let world: WorldState = world.inner().clone();
  let recordings: LevelRecordings = recordings.inner().clone();

  // Runs on the pool, because a start holds the slot while its recorder opens.
  execution
    .run_blocking("Finishing a recording", move || recordings.stop(&world))
    .await?
}
