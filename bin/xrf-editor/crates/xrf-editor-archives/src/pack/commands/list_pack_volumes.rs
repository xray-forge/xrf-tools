use std::path::PathBuf;

use xrf_archive_pack::{ArchivePackConfig, ArchivePacker};
use xrf_editor_core::TauriResult;
use xrf_fs::format_path;

/// Lists the volumes of this configuration's set that the destination already holds.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_pack_volumes")]
pub(crate) async fn archives_list_pack_volumes(config: ArchivePackConfig) -> TauriResult<Vec<PathBuf>> {
  log::info!(
    "Listing published volumes of '{}' in {}",
    config.name,
    format_path(&config.destination)
  );

  ArchivePacker::list_published_volumes(&config).map_err(String::from)
}
