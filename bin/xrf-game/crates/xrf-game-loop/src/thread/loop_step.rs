use crate::thread::loop_pause_reason::LoopPauseReason;

/// Running step: ticks under all holds until `until` is published, then holds for `reason` again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LoopStep {
  /// Tick it stops at once published.
  pub until: u64,
  /// Requester, whose hold it ends in and whose pause or resume ends it early.
  pub reason: LoopPauseReason,
}
