use xrf_editor_core::TauriResult;

use crate::describe::TextureVocabulary;

/// Returns the SDK's names for the numbers a descriptor stores.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_vocabulary")]
pub(crate) async fn textures_get_vocabulary() -> TauriResult<TextureVocabulary> {
  Ok(TextureVocabulary::describe())
}
