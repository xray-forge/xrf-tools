use std::time::Duration;

/// Summary of a written recording: the video encoder's name, the frames written, and the end of the last one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RecordSummary {
  pub encoder: String,
  pub frames: u32,
  pub duration: Duration,
}
