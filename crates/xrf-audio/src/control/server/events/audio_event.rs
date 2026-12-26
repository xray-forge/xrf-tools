use crate::control::transport::audio_transport_id::AudioTransportId;
use crate::control::transport::audio_transport_state::AudioTransportState;

/// Event sent by the control thread to its host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudioEvent {
  /// The transport's state changed. Playback, looping and failure are sent at once, and the position while it plays at
  /// most every [`crate::AudioServer::POSITION_INTERVAL`].
  TransportChanged {
    id: AudioTransportId,
    state: AudioTransportState,
  },
}
