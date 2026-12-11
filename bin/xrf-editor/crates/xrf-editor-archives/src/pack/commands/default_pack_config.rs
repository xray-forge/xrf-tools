use xrf_archive_pack::ArchivePackConfig;
use xrf_editor_core::TauriResult;

/// Hand back a packing configuration with nothing chosen yet.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "default_pack_config")]
pub(crate) async fn archives_default_pack_config() -> TauriResult<ArchivePackConfig> {
  Ok(ArchivePackConfig::new("", "", "gamedata"))
}
