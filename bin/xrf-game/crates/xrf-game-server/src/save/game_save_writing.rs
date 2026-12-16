use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A save being written, holding off another until dropped, so two quick saves never pick the same slot.
#[derive(Debug)]
pub(crate) struct GameSaveWriting(Arc<AtomicBool>);

impl GameSaveWriting {
  /// Begins a write on `is_writing`, `None` while another holds it.
  pub(crate) fn begin(is_writing: &Arc<AtomicBool>) -> Option<Self> {
    is_writing
      .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
      .ok()
      .map(|_| Self(Arc::clone(is_writing)))
  }
}

impl Drop for GameSaveWriting {
  fn drop(&mut self) {
    self.0.store(false, Ordering::Release);
  }
}
