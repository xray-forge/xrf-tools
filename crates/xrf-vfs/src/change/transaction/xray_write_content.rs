use std::sync::{Arc, Mutex};

use xrf_fs::StagedFile;

/// Content a transaction writes: bytes, or a file already staged beside the target.
#[derive(Clone, Debug)]
pub(crate) enum XrayWriteContent {
  Bytes(Vec<u8>),
  /// Staged file shared by clones of the transaction; the first commit publishes it or removes it on failure.
  Staged(Arc<Mutex<Option<StagedFile>>>),
}
