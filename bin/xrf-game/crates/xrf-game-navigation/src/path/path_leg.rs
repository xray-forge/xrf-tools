use crate::path::path_turn::PathTurn;

/// A stretch of a path as a search found it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PathLeg {
  /// Where the way turns, in order, each in a straight line from the one before, the first from the leg's start.
  pub(crate) turns: Vec<PathTurn>,
  /// Whether the goal follows the last turn in a straight line; otherwise the leg ends at its last turn, short of it.
  pub(crate) is_last: bool,
}
