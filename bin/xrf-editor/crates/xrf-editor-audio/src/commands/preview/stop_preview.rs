use tauri::State;
use xrf_audio::AudioTransportId;
use xrf_editor_core::TauriResult;

use crate::preview::PreviewTransports;

/// Stops the preview and returns it to its start.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "stop_preview")]
pub(crate) fn audio_stop_preview(
  transports: State<'_, PreviewTransports>,
  transport: AudioTransportId,
) -> TauriResult<()> {
  transports.stop(transport)
}
