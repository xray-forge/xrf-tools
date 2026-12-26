use std::sync::mpsc::Sender;

use xrf_error::XrfResult;
use xrf_renderer_contract::RenderPick;

/// Pick waiting for its viewport's next frame, at a point in CSS pixels from the viewport's corner.
pub(crate) struct PendingPick {
  pub x: f32,
  pub y: f32,
  pub is_through: bool,
  pub reply: Sender<XrfResult<RenderPick>>,
}

impl PendingPick {
  /// Replies that the pick hit nothing in the viewport's frame `frame`.
  pub(crate) fn miss(self, frame: u64) {
    let _ = self.reply.send(Ok(RenderPick { frame, hit: None }));
  }
}
