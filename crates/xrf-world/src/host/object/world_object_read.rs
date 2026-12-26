/// Result of one [`crate::WorldObjectProvider`] read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldObjectRead {
  /// The host has nothing yet; the scene's objects stay unloaded.
  Waiting,
  /// Objects are unchanged since the known revision; none were appended.
  Unchanged,
  /// Every current object was appended, at a new revision.
  Changed { revision: u64 },
}
