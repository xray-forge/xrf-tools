use tauri::State;
use tauri::ipc::Channel;
use xrf_audio::{AudioTransportId, AudioTransportState};
use xrf_editor_core::TauriResult;

use crate::preview::PreviewTransports;

/// Sends the preview's state, position included, to `states` now and on every change, until the preview closes.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "watch_preview")]
pub(crate) fn audio_watch_preview(
  transports: State<'_, PreviewTransports>,
  transport: AudioTransportId,
  states: Channel<AudioTransportState>,
) -> TauriResult<()> {
  transports.watch(transport, states)
}
