use std::path::PathBuf;

use xrf_editor_core::TauriResult;
use xrf_pack::{ArchivePatchConfig, ArchivePatcher};
use xrf_utils::{error_to_string, format_path};

/// Volumes of this configuration's set the output already holds.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_patch_volumes")]
pub(crate) async fn archives_list_patch_volumes(config: ArchivePatchConfig) -> TauriResult<Vec<PathBuf>> {
  log::info!(
    "Listing published volumes of '{}' in {}",
    config.name,
    format_path(&config.destination)
  );

  ArchivePatcher::list_published_volumes(&config).map_err(error_to_string)
}
