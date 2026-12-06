use tauri::State;
use tauri::ipc::Channel;
use xrf_audio::{AudioTransportId, AudioTransportState};
use xrf_editor_core::TauriResult;

use crate::preview::PreviewTransports;

/// Send the preview's state to `states` now and whenever it changes, its position included, until it closes.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "watch_preview")]
pub(crate) fn audio_watch_preview(
  transports: State<'_, PreviewTransports>,
  transport: AudioTransportId,
  states: Channel<AudioTransportState>,
) -> TauriResult<()> {
  transports.watch(transport, states)
}
