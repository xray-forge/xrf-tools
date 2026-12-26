use std::any::Any;
use std::sync::Arc;

use crate::source::XrayFileStamp;

/// Retained value with its size and age.
#[derive(Debug)]
pub(crate) struct XrayCacheEntry {
  pub(crate) value: Arc<dyn Any + Send + Sync>,
  pub(crate) bytes: u64,
  /// Stamp of the file when it was read; `None` for an archived copy.
  pub(crate) stamp: Option<XrayFileStamp>,
  /// Insertion number among all entries; the lowest is evicted first.
  pub(crate) order: u64,
}
