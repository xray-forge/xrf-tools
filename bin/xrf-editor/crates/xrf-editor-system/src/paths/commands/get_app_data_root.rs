use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;

/// Returns the directory of the application's files, such as its logs: the first candidate with a Unicode path.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_app_data_root")]
pub(crate) async fn system_get_app_data_root(directories: State<'_, EditorDirectories>) -> TauriResult<String> {
  directories
    .get_app_data_root()
    .ok_or_else(|| String::from("No application data directory has a Unicode path"))
}
