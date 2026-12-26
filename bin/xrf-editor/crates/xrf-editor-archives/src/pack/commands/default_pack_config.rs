use xrf_archive_pack::ArchivePackConfig;
use xrf_editor_core::TauriResult;

/// Returns the default packing configuration, with nothing chosen yet.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "default_pack_config")]
pub(crate) async fn archives_default_pack_config() -> TauriResult<ArchivePackConfig> {
  let mut config: ArchivePackConfig = ArchivePackConfig::new("", "", "gamedata");

  // Written out, because the form shows this value as both the setting and its maximum.
  config.volume_settings.max_volume_size = config.volume_settings.get_volume_cap();

  Ok(config)
}
