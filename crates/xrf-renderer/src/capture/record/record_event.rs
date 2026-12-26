use xrf_error::XrfError;

use crate::capture::record::record_frame::RecordFrame;

/// Message from a recording to its recorder.
#[derive(Debug)]
pub enum RecordEvent {
  /// A frame is back from the GPU, ready to read.
  Frame(RecordFrame),
  /// The recording stopped, for example because its viewport or the GPU is gone; no more frames follow.
  Stopped { error: XrfError },
}
