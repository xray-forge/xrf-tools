use std::time::Duration;

/// Command to an open transport, matching the methods of [`crate::AudioTransport`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioTransportCommand {
  Play,
  Pause,
  Stop,
  Seek(Duration),
  SetLooped(bool),
}
