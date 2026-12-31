use xrf_error::XrfError;
use xrf_renderer_contract::RenderCaptureCopy;

use crate::capture::capture_shot::CaptureShot;

/// Progress message a capture sends to its caller.
#[derive(Debug)]
pub enum CaptureEvent {
  /// Shots drawn so far and in total; sent first with none drawn.
  Progress { drawn: u32, total: u32 },
  /// The capture still runs or waits. Sent every frame, so one whose caller is gone ends; it is no progress.
  Running,
  /// A shot read back at its drawn size, a map tile or an object with its coverage in alpha, ready for the caller to
  /// read.
  Shot {
    shot: CaptureShot,
    capture: RenderCaptureCopy,
  },
  /// All shots were read back.
  Finished,
  /// The capture stopped, on request or on a failure, and reads back nothing more.
  Stopped { error: XrfError },
}
