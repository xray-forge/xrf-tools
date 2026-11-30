use crate::thread::loop_pause_reason::LoopPauseReason;

/// A step running on the loop's thread: it ticks under every hold until `until` is published, then holds the loop for
/// `reason` again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LoopStep {
  /// The tick it holds still at once published.
  pub until: u64,
  /// Who asked it, whose hold it ends in, and whose pause or resume ends it early.
  pub reason: LoopPauseReason,
}
