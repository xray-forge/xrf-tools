use std::time::Duration;

use tauri::State;
use xrf_audio::AudioTransportId;
use xrf_editor_core::TauriResult;

use crate::preview::PreviewTransports;

/// Moves the preview to `position` in milliseconds, clamped to the sound.
///
/// A playing preview continues from there, and any other is paused there.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "seek_preview")]
pub(crate) fn audio_seek_preview(
  transports: State<'_, PreviewTransports>,
  transport: AudioTransportId,
  position: u64,
) -> TauriResult<()> {
  transports.seek(transport, Duration::from_millis(position))
}
