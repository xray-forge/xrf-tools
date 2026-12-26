/// Effect of a change on its path.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum XrayChangeKind {
  /// The mount holds other bytes for the path.
  Modified,
  /// The mount holds a new path.
  Created,
  /// The mount no longer holds the path.
  Deleted,
}
