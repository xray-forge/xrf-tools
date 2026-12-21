use std::path::PathBuf;

/// A file on disk a transaction's author read, which must still look as it did when the commit writes.
#[derive(Clone, Debug)]
pub(crate) struct XrayUnchangedFile {
  pub file: PathBuf,
  /// Its [`crate::XrayFileStamp::get_fingerprint`] as read, or `None` where nothing was there.
  pub fingerprint: Option<u64>,
}
