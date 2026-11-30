use crate::feed::loop_pace::LoopPace;

/// How the loop took a pause or a resume: the pace it left, published before this is answered, and the step it ended,
/// where one ran for the same reason.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoopPaceTaken {
  /// How the loop moves once it took it.
  pub pace: LoopPace,
  /// The tick the step it ended was to run to; none where no step of its reason ran.
  pub ended_step: Option<u64>,
}
