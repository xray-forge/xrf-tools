use crate::path::path_turn::PathTurn;

/// Stretch of a path found by one search.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PathLeg {
  /// Turns in order, each in a straight line from the one before, the first from the leg's start.
  pub(crate) turns: Vec<PathTurn>,
  /// Whether the goal follows the last turn in a straight line; otherwise the leg ends at that turn, short of the goal.
  pub(crate) is_last: bool,
}
