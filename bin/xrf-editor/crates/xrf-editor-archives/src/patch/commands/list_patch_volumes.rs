use std::path::PathBuf;

use xrf_archive_pack::{ArchivePatchConfig, ArchivePatcher};
use xrf_editor_core::TauriResult;
use xrf_fs::format_path;

/// Lists the volumes of this configuration's set that the output already holds.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_patch_volumes")]
pub(crate) async fn archives_list_patch_volumes(config: ArchivePatchConfig) -> TauriResult<Vec<PathBuf>> {
  log::info!(
    "Listing published volumes of '{}' in {}",
    config.name,
    format_path(&config.destination)
  );

  ArchivePatcher::list_published_volumes(&config).map_err(String::from)
}
