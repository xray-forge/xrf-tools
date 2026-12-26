use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;

/// Returns the directory tools write to when no output directory is configured.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_default_output_root")]
pub(crate) async fn system_get_default_output_root(directories: State<'_, EditorDirectories>) -> TauriResult<String> {
  directories
    .get_output_root()
    .ok_or_else(|| String::from("No available output root has a Unicode path"))
}
