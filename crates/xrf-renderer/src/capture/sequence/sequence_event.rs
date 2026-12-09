use xrf_error::XrfError;

use crate::capture::sequence::sequence_gbuffer_flags::SequenceGBufferFlags;
use crate::contract::capture::render_capture::RenderCapture;

/// What a sequence tells its caller as it goes.
#[derive(Debug)]
pub enum SequenceEvent {
  /// A frame read back: its place among the frames read back, the sample of it a reference drew (none otherwise), the
  /// scene's seconds it was drawn at, the finished frame at the viewport's size and its G-buffer's flags.
  Shot {
    index: u32,
    sample: Option<u32>,
    time: f64,
    picture: RenderCapture,
    flags: SequenceGBufferFlags,
  },
  /// Every frame was read back.
  Finished,
  /// It stopped, asked to or failing, and reads back nothing more.
  Stopped { error: XrfError },
}
