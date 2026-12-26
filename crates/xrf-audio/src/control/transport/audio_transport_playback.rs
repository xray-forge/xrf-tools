use serde::{Deserialize, Serialize};

/// Playback state of a transport, as in a media element.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AudioTransportPlayback {
  /// At the start, before playing or after a stop.
  Stopped,
  Playing,
  /// Held at a paused or sought position.
  Paused,
  /// Played to its end without looping; playing again starts over.
  Ended,
}
