use tauri::State;
use xrf_audio::AudioTransportId;
use xrf_editor_core::TauriResult;

use crate::preview::PreviewTransports;

/// Put the preview back at its start, silent.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "stop_preview")]
pub(crate) fn audio_stop_preview(
  transports: State<'_, PreviewTransports>,
  transport: AudioTransportId,
) -> TauriResult<()> {
  transports.stop(transport)
}
