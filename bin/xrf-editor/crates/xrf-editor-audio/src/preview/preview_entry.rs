use std::sync::Arc;

use tauri::ipc::Channel;
use xrf_audio::AudioTransportState;

/// Open preview of a page.
pub(super) struct PreviewEntry {
  /// Label of the window whose page opened the preview.
  pub(super) window: String,
  /// Encoded sound, kept to read its waveform.
  pub(super) bytes: Arc<[u8]>,
  pub(super) watcher: Option<Channel<AudioTransportState>>,
}
