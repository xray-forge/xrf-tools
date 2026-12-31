/// Disk usage of one client's store.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AppCacheStoreUsage {
  pub entries: u64,
  pub bytes: u64,
}
