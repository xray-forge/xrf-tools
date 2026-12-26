use serde::{Deserialize, Serialize};

/// Lifecycle state of a voice, as last reported by the audio thread.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AudioVoiceState {
  /// Requested and not yet taken up by the audio thread, which happens with the next block.
  Starting,
  Playing,
  Paused,
  /// Played to its end or stopped.
  Ended,
}

impl AudioVoiceState {
  pub(crate) fn to_code(self) -> u8 {
    match self {
      Self::Starting => 0,
      Self::Playing => 1,
      Self::Paused => 2,
      Self::Ended => 3,
    }
  }

  pub(crate) fn from_code(code: u8) -> Self {
    match code {
      1 => Self::Playing,
      2 => Self::Paused,
      3 => Self::Ended,
      _ => Self::Starting,
    }
  }
}
