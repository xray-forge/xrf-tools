use xrf_archive_pack::ArchiveVolumeSettings;
use xrf_editor_core::TauriResult;

/// Keys of the header a set written with these settings will not hold, for a pack's or a patch's confirmation to name:
/// an `.xrfdb` volume keeps only where it mounts.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_unstored_header_keys")]
pub(crate) async fn archives_list_unstored_header_keys(settings: ArchiveVolumeSettings) -> TauriResult<Vec<String>> {
  Ok(
    settings
      .list_unstored_header_keys()
      .into_iter()
      .map(String::from)
      .collect(),
  )
}
