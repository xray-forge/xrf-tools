use std::time::Duration;

/// What one client's store read and wrote since its caches were opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AppCacheStats {
  /// Reads whose entry the client could use.
  pub hits: u64,
  /// Reads whose entry the client refused (`DerivedDataCache::refuse`), such as a damaged one, and derived again.
  pub refused: u64,
  /// Reads that found no entry.
  pub misses: u64,
  /// Reads whose entry exists but could not be read.
  pub failed_reads: u64,
  /// Bytes of the entries read, refused ones included.
  pub read_bytes: u64,
  /// Time spent deriving what the store could not give, summed over threads.
  pub derive_time: Duration,
  pub writes: u64,
  /// Writes that kept nothing.
  pub failed_writes: u64,
  pub written_bytes: u64,
}
