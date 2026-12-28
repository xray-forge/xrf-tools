/// What one client's store holds on disk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AppCacheStoreUsage {
  pub entries: u64,
  pub bytes: u64,
}
