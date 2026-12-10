use xrf_renderer_contract::RenderViewportId;

use crate::capture::sequence::sequence_shot::SequenceShot;

/// A sequence's frame copied out of a viewport's frame, on its way back.
pub(crate) struct SequenceCopy {
  pub viewport: RenderViewportId,
  pub shot: SequenceShot,
}
