use xrf_editor_core::TauriResult;
use xrf_pack::ArchivePackConfig;

/// Read a packing configuration file over the configuration the caller holds.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "import_pack_config")]
pub(crate) async fn archives_import_pack_config(
  path: &str,
  config: ArchivePackConfig,
) -> TauriResult<ArchivePackConfig> {
  log::info!("Importing pack config: {path}");

  config.with_config_file(path).map_err(String::from)
}
