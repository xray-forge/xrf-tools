use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::control::transport::audio_transport_playback::AudioTransportPlayback;

/// State of a transport for a player to show.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioTransportState {
  pub playback: AudioTransportPlayback,
  /// Current position in the sound.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub position: Duration,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  pub is_looped: bool,
  /// Reason playing failed: the stream stopped decoding, or the audio thread refused the voice.
  pub failure: Option<String>,
}
