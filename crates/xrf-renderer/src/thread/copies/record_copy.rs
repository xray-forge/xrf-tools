use xrf_renderer_contract::RenderViewportId;

use crate::capture::record::record_shot::RecordShot;

/// A recording frame copied out of a viewport, awaiting readback.
pub(crate) struct RecordCopy {
  pub viewport: RenderViewportId,
  pub shot: RecordShot,
}
