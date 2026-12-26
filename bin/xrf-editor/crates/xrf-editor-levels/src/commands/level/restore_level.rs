use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;
use xrf_level_source::{SelectedLevel, SelectedLevelDescription};

use crate::level::SelectedLevels;

/// Restores the newest level `tool` opened in the calling window without reading it again, for a page attaching to it
/// or refreshing after a commit. Its parts have their own queries.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_level")]
pub(crate) async fn levels_restore_level(
  levels: State<'_, SelectedLevels>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<SelectedLevelDescription>> {
  Ok(
    levels
      .restore_as(&SessionScope::of(&window, tool), SelectedLevel::describe)
      .into(),
  )
}
