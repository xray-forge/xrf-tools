use std::sync::{Mutex, MutexGuard, PoisonError};

/// Process-wide lock held for every call into NGX, whose methods are not thread-safe on any device (`nvsdk_ngx.h`).
static NGX: Mutex<()> = Mutex::new(());

/// Access to NGX's process-wide lock.
pub(crate) struct NgxLock;

impl NgxLock {
  /// Takes NGX's lock until the guard drops; taking it twice on one thread deadlocks.
  pub(crate) fn hold() -> MutexGuard<'static, ()> {
    NGX.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
