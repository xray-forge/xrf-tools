use std::sync::Arc;

/// One content the store holds, and when it was last put or read.
pub(crate) struct HeldContent {
  pub bytes: Arc<[u8]>,
  /// The store's count of puts and reads when this was last reached: the least is let go first.
  pub reached: u64,
}
