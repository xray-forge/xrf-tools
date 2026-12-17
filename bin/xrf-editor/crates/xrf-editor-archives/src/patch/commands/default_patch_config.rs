use xrf_archive_pack::ArchivePatchConfig;
use xrf_editor_core::TauriResult;

/// Returns the format defaults with empty paths and the volume name `patch`.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "default_patch_config")]
pub(crate) async fn archives_default_patch_config() -> TauriResult<ArchivePatchConfig> {
  let mut config: ArchivePatchConfig = ArchivePatchConfig::new("", "", "patch");

  // Spelled out, since the form offers the cap to change and takes it for the most it may be.
  config.volume_settings.max_volume_size = config.volume_settings.get_volume_cap();

  Ok(config)
}
