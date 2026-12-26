use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldSurfaceGeometry;

use crate::world::WorldState;

/// Counts what each shader table entry of a viewport's level draws across the resident sectors.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "measure_surfaces")]
pub(crate) async fn render_measure_surfaces(
  world: State<'_, WorldState>,
  execution: State<'_, ExecutionState>,
  viewport: RenderViewportId,
) -> TauriResult<Vec<WorldSurfaceGeometry>> {
  world
    .read(&execution, "Measuring a level's surfaces", move |world| {
      world.measure_surfaces(viewport)
    })
    .await
}
