use xrf_error::XrfError;
use xrf_renderer_contract::RenderCaptureCopy;

use crate::capture::sequence::sequence_gbuffer_flags::SequenceGBufferFlags;

/// What a sequence tells its caller as it goes.
#[derive(Debug)]
pub enum SequenceEvent {
  /// A frame read back: its place among the frames read back, the sample of it a reference drew (none otherwise), the
  /// scene's seconds it was drawn at, the finished frame at the viewport's size for the caller to read and its
  /// G-buffer's flags.
  Shot {
    index: u32,
    sample: Option<u32>,
    time: f64,
    picture: RenderCaptureCopy,
    flags: SequenceGBufferFlags,
  },
  /// Every frame was read back.
  Finished,
  /// It stopped, asked to or failing, and reads back nothing more.
  Stopped { error: XrfError },
}
