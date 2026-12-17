use xrf_archive_pack::ArchivePackConfig;
use xrf_editor_core::TauriResult;

/// Hand back a packing configuration with nothing chosen yet.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "default_pack_config")]
pub(crate) async fn archives_default_pack_config() -> TauriResult<ArchivePackConfig> {
  let mut config: ArchivePackConfig = ArchivePackConfig::new("", "", "gamedata");

  // Spelled out, since the form offers the cap to change and takes it for the most it may be.
  config.volume_settings.max_volume_size = config.volume_settings.get_volume_cap();

  Ok(config)
}
