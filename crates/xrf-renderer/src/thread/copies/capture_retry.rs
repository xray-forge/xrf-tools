use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_scene::CaptureReply;

/// Capture whose window gave no image this frame, returned to its viewport for the next presented frame.
pub(crate) struct CaptureRetry {
  pub viewport: RenderViewportId,
  pub reply: CaptureReply,
}
