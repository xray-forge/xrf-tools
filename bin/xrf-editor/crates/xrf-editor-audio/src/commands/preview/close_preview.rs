use tauri::State;
use xrf_audio::AudioTransportId;

use crate::preview::PreviewTransports;

/// Stops and closes the preview; one already closed is ignored.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_preview")]
pub(crate) fn audio_close_preview(transports: State<'_, PreviewTransports>, transport: AudioTransportId) {
  transports.close(transport);
}
