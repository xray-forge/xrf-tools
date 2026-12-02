/// Source of a level's start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelStartOrigin {
  /// Actor position of another level's changer leading here.
  Arrival,
  /// Level's own actor spawn.
  Actor,
}
