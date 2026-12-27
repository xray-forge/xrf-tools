use crate::change::XrayWalkedMount;
use crate::mount::XrayMountId;

/// Loose mounts read again from disk by [`XrayVfsHost::read_again`](crate::XrayVfsHost::read_again), to compare with
/// the newest snapshot.
#[derive(Debug)]
pub struct XrayDiskReading {
  /// Count of the host's own changes to the disk before the read; once it moves, the read is stale.
  pub(crate) disk_changes: u64,
  /// Mounts to compare, those that could not be read included.
  pub(crate) mounts: Vec<XrayMountId>,
  pub(crate) walked: Vec<XrayWalkedMount>,
}
