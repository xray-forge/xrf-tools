use xrf_icon_renderer::IconRenderConfig;

/// The section `name` an item's configs draw its icon by as `config` says, for an item to name (`inv_icon_render`).
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "write_icon_section")]
pub(crate) fn visuals_write_icon_section(name: String, config: IconRenderConfig) -> String {
  config.write_section(&name)
}
