use std::sync::Arc;

use crate::vfs::cache::flight::{XrayCacheFlight, XrayCacheFlightGuard};

/// Role of a caller towards a key it wants loaded.
pub(crate) enum XrayCacheFlightClaim<'a> {
  /// This caller runs the load. Dropping the guard releases the waiters, however the load ended.
  Owned(XrayCacheFlightGuard<'a>),
  /// Another thread is loading the key; [`XrayCacheFlight::wait`] returns when it is done.
  Waiting(Arc<XrayCacheFlight>),
  /// This thread is already loading the key further up its own stack.
  Reentrant,
}
