use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldLevelFindings;

use crate::world::WorldState;

/// Returns what a viewport's level could not draw: drawables the packer left out, and unread sectors and spawned
/// models.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_findings")]
pub(crate) async fn render_describe_findings(
  world: State<'_, WorldState>,
  execution: State<'_, ExecutionState>,
  viewport: RenderViewportId,
) -> TauriResult<WorldLevelFindings> {
  world
    .read(&execution, "Describing a level's problems", move |world| {
      world.describe_findings(viewport)
    })
    .await
}
