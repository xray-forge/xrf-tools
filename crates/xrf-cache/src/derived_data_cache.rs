use std::time::Duration;

use crate::derived_data_key::DerivedDataKey;

/// Store of data derived from game files, kept between runs.
///
/// Data that is read whole and derived when missing goes through [`crate::DerivedData::read`], which makes these calls.
pub trait DerivedDataCache: Send + Sync + 'static {
  /// Returns the bytes kept under `key`, or `None` when there are none or they cannot be read.
  ///
  /// A key does not prove what it names, so the caller validates the bytes as any other read.
  fn get(&self, key: DerivedDataKey) -> Option<Vec<u8>>;

  /// Notes that the caller cannot use the bytes [`Self::get`] returned for `key` and derives the data again.
  fn refuse(&self, key: DerivedDataKey);

  /// Notes that the caller derived the data of `key` in `elapsed`.
  fn note_derived(&self, key: DerivedDataKey, elapsed: Duration);

  /// Keeps `bytes` under `key`, replacing earlier ones. The cache reports a failed write itself, and a later run
  /// derives the data again.
  fn put(&self, key: DerivedDataKey, bytes: &[u8]);
}
