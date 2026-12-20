use crate::derived_data_key::DerivedDataKey;

/// Where data derived from game files is kept between runs, so a run derives only what its inputs changed; a host hands
/// one to each system that derives data, or none for every run to derive it again. What a cache returns is checked as any other read,
/// since a key is never proof of what it names.
pub trait DerivedDataCache: Send + Sync + 'static {
  /// The bytes kept under `key`; none where none are kept or they cannot be read.
  fn get(&self, key: DerivedDataKey) -> Option<Vec<u8>>;

  /// Keeps `bytes` under `key`, over what was kept before; a write that fails is the cache's to report, and costs only
  /// a later run deriving the data again.
  fn put(&self, key: DerivedDataKey, bytes: &[u8]);
}
