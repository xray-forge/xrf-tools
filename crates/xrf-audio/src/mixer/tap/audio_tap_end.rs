use std::fmt;

/// Reason a tap's stream ended before its reader dropped it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AudioTapEnd {
  /// The mixer changed its rate because a new device opened. Everything before the end is complete, at `from` frames a
  /// second.
  RateChanged { from: u32, to: u32 },
}

impl fmt::Display for AudioTapEnd {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::RateChanged { from, to } => write!(
        formatter,
        "the audio went from {from} Hz to {to} Hz, as another device opened"
      ),
    }
  }
}
