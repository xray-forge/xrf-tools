use xrf_error::XrfError;
use xrf_renderer_contract::RenderCaptureCopy;

use crate::capture::sequence::sequence_gbuffer_flags::SequenceGBufferFlags;

/// Progress message a sequence sends to its caller.
#[derive(Debug)]
pub enum SequenceEvent {
  /// A frame read back at the viewport's size, with its G-buffer flags.
  ///
  /// It carries its index among the frames read back, its sample in a reference sequence, and its scene time in
  /// seconds.
  Shot {
    index: u32,
    sample: Option<u32>,
    time: f64,
    picture: RenderCaptureCopy,
    flags: SequenceGBufferFlags,
  },
  /// All frames were read back.
  Finished,
  /// The sequence stopped, on request or on a failure, and reads back nothing more.
  Stopped { error: XrfError },
}
