/// Result of one [`crate::WorldObjectProvider`] read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldObjectRead {
  /// Nothing to place yet; the scene's objects stay unloaded.
  Waiting,
  /// Objects unchanged since the given revision; nothing appended.
  Unchanged,
  /// Every current object appended, at a new revision.
  Changed { revision: u64 },
}
