use tauri::State;
use xrf_audio::AudioTransportId;
use xrf_editor_core::TauriResult;

use crate::preview::PreviewTransports;

/// Hold the preview where it plays now.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "pause_preview")]
pub(crate) fn audio_pause_preview(
  transports: State<'_, PreviewTransports>,
  transport: AudioTransportId,
) -> TauriResult<()> {
  transports.pause(transport)
}
