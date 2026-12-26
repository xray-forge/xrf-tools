use std::sync::Arc;

/// Stored content with the time of its last use.
pub(crate) struct HeldContent {
  pub bytes: Arc<[u8]>,
  /// Value of the store's use counter at the last put or read; the lowest is dropped first.
  pub reached: u64,
}
