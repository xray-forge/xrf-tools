use crate::goal::move_goal::MoveGoal;
use crate::goal::move_source::MoveSource;

/// Move requested by the strongest goal source this tick. It is never kept, so a source that stops asking lets go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoveRequest {
  /// Stand, keeping the path, so that its source walks on afterwards.
  Hold,
  /// Walk to the source's goal.
  Go { source: MoveSource, goal: MoveGoal },
}
