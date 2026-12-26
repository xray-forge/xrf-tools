use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_translation::TranslationProjectMode;
use xrf_vfs::XrayRoots;

/// Returns the project layout the roots look like, for the open form to preselect; they are searched on the pool.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "detect_mode")]
pub(crate) async fn translations_detect_mode(
  roots: XrayRoots,
  execution: State<'_, ExecutionState>,
) -> TauriResult<TranslationProjectMode> {
  execution
    .run_blocking("Detecting a translations layout", move || {
      let mode: TranslationProjectMode = TranslationProjectMode::detect(&roots)?;

      log::info!(
        "Detected translations layout across {} root(s): {:?}",
        roots.roots.len(),
        mode
      );

      Ok(mode)
    })
    .await?
}
