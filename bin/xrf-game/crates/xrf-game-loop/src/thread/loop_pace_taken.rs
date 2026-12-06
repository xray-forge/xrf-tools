use crate::snapshot::loop_pace::LoopPace;

/// Result of a pause or resume: the new pace, published first, and the step it ended, if one ran for the same reason.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoopPaceTaken {
  /// Pace after the change.
  pub pace: LoopPace,
  /// Target tick of the ended step; `None` when no step of this reason ran.
  pub ended_step: Option<u64>,
}
