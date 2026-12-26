use crate::snapshot::loop_pace::LoopPace;

/// Reply to a pause or resume: the new pace, already published, and the step it ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoopPaceTaken {
  /// Pace after the change.
  pub pace: LoopPace,
  /// Target tick of the ended step; `None` when the reason had no step running.
  pub ended_step: Option<u64>,
}
