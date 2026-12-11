use xrf_archive_pack::ArchivePatchConfig;
use xrf_editor_core::TauriResult;

/// Read a patching configuration file over the configuration the caller holds.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "import_patch_config")]
pub(crate) async fn archives_import_patch_config(
  path: &str,
  config: ArchivePatchConfig,
) -> TauriResult<ArchivePatchConfig> {
  log::info!("Importing patch config: {path}");

  config.with_config_file(path).map_err(String::from)
}
