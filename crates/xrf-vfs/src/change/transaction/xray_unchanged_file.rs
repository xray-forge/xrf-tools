use std::path::PathBuf;

use crate::XrayFileStamp;

/// Host file that must be unchanged when the transaction commits.
#[derive(Clone, Debug)]
pub(crate) struct XrayUnchangedFile {
  pub file: PathBuf,
  /// Stamp when read, to the millisecond, or `None` when nothing was there.
  pub stamp: Option<XrayFileStamp>,
}
