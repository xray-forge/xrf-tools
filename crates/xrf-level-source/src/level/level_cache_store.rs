/// Where a level keeps data derived from its files for the next open, which the application reads and writes for it;
/// an entry's name says what it was derived from.
pub trait LevelCacheStore: Send + Sync + 'static {
  /// The bytes kept under a name, none where none are kept or they cannot be read.
  fn read_cached(&self, name: &str) -> Option<Vec<u8>>;

  /// Keeps bytes under a name, over what was kept before; a write that fails is the store's to report.
  fn write_cached(&self, name: &str, bytes: &[u8]);
}
