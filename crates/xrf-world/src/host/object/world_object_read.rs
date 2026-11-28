/// What one read of a [`crate::WorldObjectFeed`] answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldObjectRead {
  /// It has nothing to stand yet: the scene's objects are not loaded while it answers this.
  Waiting,
  /// What stands is what it answered at the revision the world gave; it appended nothing.
  Unchanged,
  /// It appended every object that stands now, at a revision other than the one the world gave.
  Changed { revision: u64 },
}
