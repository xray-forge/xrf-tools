use std::time::Duration;

/// Sample of a recording, timed from its zero.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum RecordSample {
  /// BGRA frame at the recording's size, rows top down, shown from `time` for `duration`.
  Frame {
    bgra: Vec<u8>,
    time: Duration,
    duration: Duration,
  },
  /// Interleaved sound from -1 to 1, starting at the recording's sound frame `at`.
  Sound { samples: Vec<f32>, at: u64 },
}
