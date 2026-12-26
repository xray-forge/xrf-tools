use crate::thread::loop_pause_reason::LoopPauseReason;

/// Running step: the loop ticks despite its holds until `until` is published, then holds for `reason`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LoopStep {
  /// Tick it stops at once published.
  pub until: u64,
  /// Requester, whose pause or resume ends the step early.
  pub reason: LoopPauseReason,
}
