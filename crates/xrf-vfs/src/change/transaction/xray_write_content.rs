use std::sync::{Arc, Mutex};

use xrf_utils::StagedFile;

/// Content a transaction writes to a path: bytes, or a file already staged beside the target.
#[derive(Clone, Debug)]
pub(crate) enum XrayWriteContent {
  Bytes(Vec<u8>),
  /// Staged file shared by transaction clones and spent by the first commit, which publishes it or removes it on
  /// failure.
  Staged(Arc<Mutex<Option<StagedFile>>>),
}
