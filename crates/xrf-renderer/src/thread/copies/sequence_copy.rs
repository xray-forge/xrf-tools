use crate::capture::sequence::sequence_shot::SequenceShot;
use crate::contract::viewport::render_viewport_id::RenderViewportId;

/// A sequence's frame copied out of a viewport's frame, on its way back.
pub(crate) struct SequenceCopy {
  pub viewport: RenderViewportId,
  pub shot: SequenceShot,
}
