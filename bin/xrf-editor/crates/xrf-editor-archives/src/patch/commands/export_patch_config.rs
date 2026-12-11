use xrf_archive_pack::ArchivePatchConfig;
use xrf_editor_core::TauriResult;

/// Write the comparison scope and header of a configuration out as a patching configuration file.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "export_patch_config")]
pub(crate) async fn archives_export_patch_config(path: &str, config: ArchivePatchConfig) -> TauriResult<()> {
  log::info!("Exporting patch config: {path}");

  config.write_config_to_path(path).map_err(String::from)
}
