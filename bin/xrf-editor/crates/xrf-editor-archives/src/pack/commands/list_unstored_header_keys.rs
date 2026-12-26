use xrf_archive_pack::ArchiveVolumeSettings;
use xrf_editor_core::TauriResult;

/// Lists the header keys that a set written with these settings does not store, which a pack or patch confirmation
/// names. An `.xrfdb` volume stores only its mount path.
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
