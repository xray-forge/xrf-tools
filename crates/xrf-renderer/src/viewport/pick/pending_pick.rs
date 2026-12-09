use std::sync::mpsc::Sender;

use xrf_error::XrfResult;

use crate::contract::viewport::render_pick::RenderPick;

/// A pick waiting for its viewport's next frame: where, in CSS pixels from the viewport's corner, whether it passes the
/// translucent surfaces by, and who to tell.
pub(crate) struct PendingPick {
  pub x: f32,
  pub y: f32,
  pub is_through: bool,
  pub reply: Sender<XrfResult<RenderPick>>,
}

impl PendingPick {
  /// Answers it as meeting nothing, as of its viewport's frame `frame`.
  pub(crate) fn miss(self, frame: u64) {
    let _ = self.reply.send(Ok(RenderPick { frame, hit: None }));
  }
}
