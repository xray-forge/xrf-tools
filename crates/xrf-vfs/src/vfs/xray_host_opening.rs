use crate::mount::XrayOpenedSources;

/// Sources a host opened for a plan before its mount lock, with the disk change count at that time. If the count has
/// moved since, the sources may be stale.
#[derive(Debug)]
pub(crate) struct XrayHostOpening {
  pub(crate) disk_changes: u64,
  pub(crate) sources: XrayOpenedSources,
}
