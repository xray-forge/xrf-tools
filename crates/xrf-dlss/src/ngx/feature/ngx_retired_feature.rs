use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::ngx::bindings::NVSDK_NGX_Handle;

/// Dropped feature, released once the device has finished the work submitted with it.
pub(crate) struct NgxRetiredFeature {
  pub(crate) handle: *mut NVSDK_NGX_Handle,
  /// Whether the device has finished the work submitted before the feature was dropped.
  is_done: Arc<AtomicBool>,
}

impl NgxRetiredFeature {
  /// Retires `handle` until the work submitted to `queue` so far is done.
  pub(crate) fn new(handle: *mut NVSDK_NGX_Handle, queue: &wgpu::Queue) -> Self {
    let is_done: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let signal: Arc<AtomicBool> = Arc::clone(&is_done);

    queue.on_submitted_work_done(move || signal.store(true, Ordering::Release));

    Self { handle, is_done }
  }

  /// Returns whether that work was done at the device's last poll.
  pub(crate) fn is_done(&self) -> bool {
    self.is_done.load(Ordering::Acquire)
  }
}
