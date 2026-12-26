use tauri::State;
use xrf_dialog::DialogProjectMode;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_vfs::XrayRoots;

/// Detects the dialogs layout of `roots`, which the open form preselects.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "detect_mode")]
pub(crate) async fn dialogs_detect_mode(
  roots: XrayRoots,
  execution: State<'_, ExecutionState>,
) -> TauriResult<DialogProjectMode> {
  execution
    .run_blocking("Detecting a dialogs layout", move || {
      let mode: DialogProjectMode = DialogProjectMode::detect(&roots)?;

      log::info!(
        "Detected dialogs layout across {} root(s): {:?}",
        roots.roots.len(),
        mode
      );

      Ok(mode)
    })
    .await?
}
