use crate::mount::XrayOpenedSources;

/// What a host opened of a plan before taking its mount lock, with how many changes on disk it had counted by then: a
/// count that moved since means the sources may not be what stands on disk.
#[derive(Debug)]
pub(crate) struct XrayHostOpening {
  pub(crate) disk_changes: u64,
  pub(crate) sources: XrayOpenedSources,
}
