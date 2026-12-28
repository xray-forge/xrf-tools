use crate::path::navigation_turn::NavigationTurn;

/// Stretch of a path found by one search.
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationLeg {
  /// Turns in order, the first walked to from the leg's start.
  pub turns: Vec<NavigationTurn>,
  /// Whether the goal follows the last turn in a straight line; otherwise the leg ends at that turn, short of the goal.
  pub is_last: bool,
}
