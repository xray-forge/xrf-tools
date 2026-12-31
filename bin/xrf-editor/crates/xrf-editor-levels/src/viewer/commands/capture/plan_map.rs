use xrf_level_map_renderer::LevelMapRequest;

use crate::viewer::export::map::MapPlanOutcome;

/// Returns the size and quality a level map would be captured at, and the supersampling its size allows.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "plan_map")]
pub(crate) fn levels_plan_map(map: LevelMapRequest) -> MapPlanOutcome {
  MapPlanOutcome::new(&map)
}
