use xrf_icon_renderer::IconRenderConfig;

/// Formats `config` as the config section `name`, which an item refers to by `inv_icon_render`.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "write_icon_section")]
pub(crate) fn items_write_icon_section(name: String, config: IconRenderConfig) -> String {
  config.write_section(&name)
}
