use crate::navigation::move_goal::MoveGoal;

/// What the strongest goal source asks of a creature's move this tick, never kept: a source that stops asking has let
/// go, and the next one is already asking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoveRequest {
  /// Stand, keeping the path walked, so a source whose goal it was walks on after.
  Hold,
  /// Walk to the goal.
  Go(MoveGoal),
}
