use std::time::Duration;

use crate::viewer::recording::writer::RecordSoundFormat;

/// Format of a recording: its frame size, which H.264 requires to be even, its frame interval, and its sound, if any.
///
/// The file declares the interval as its frame rate, but each frame is shown by its own time and duration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RecordFormat {
  pub width: u32,
  pub height: u32,
  pub frame: Duration,
  pub sound: Option<RecordSoundFormat>,
}
