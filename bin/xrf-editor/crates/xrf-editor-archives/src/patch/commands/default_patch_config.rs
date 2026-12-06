use xrf_editor_core::TauriResult;
use xrf_pack::ArchivePatchConfig;

/// Returns the format defaults with empty paths and the volume name `patch`.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "default_patch_config")]
pub(crate) async fn archives_default_patch_config() -> TauriResult<ArchivePatchConfig> {
  Ok(ArchivePatchConfig::new("", "", "patch"))
}
