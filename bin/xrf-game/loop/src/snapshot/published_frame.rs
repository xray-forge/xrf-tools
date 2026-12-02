use std::sync::Arc;
use std::time::Instant;

use crate::snapshot::loop_frame::LoopFrame;

/// Frame and the instant its tick is due.
#[derive(Debug)]
pub(crate) struct PublishedFrame<F> {
  pub at: Instant,
  pub frame: Arc<LoopFrame<F>>,
}

impl<F> Clone for PublishedFrame<F> {
  fn clone(&self) -> Self {
    Self {
      at: self.at,
      frame: Arc::clone(&self.frame),
    }
  }
}
