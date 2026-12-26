/// Puts a message on a Tracy capture's timeline; does nothing in a build without Tracy.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "mark_profile")]
pub(crate) fn render_mark_profile(text: String) {
  xrf_profiler::send_message(&text);
}
