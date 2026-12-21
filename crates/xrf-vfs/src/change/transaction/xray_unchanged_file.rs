use std::path::PathBuf;

use crate::XrayFileStamp;

/// A file on disk a transaction's author read, which must still look as it did when the commit writes.
#[derive(Clone, Debug)]
pub(crate) struct XrayUnchangedFile {
  pub file: PathBuf,
  /// Its stamp as read, to the millisecond, or `None` where nothing was there.
  pub stamp: Option<XrayFileStamp>,
}
