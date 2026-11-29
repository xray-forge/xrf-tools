use crate::thread::loop_pause_reason::LoopPauseReason;

/// A step running on the loop's thread: it ticks under every hold until `until` is published, then holds the loop for
/// `reason` again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LoopStep {
  pub until: u64,
  pub reason: LoopPauseReason,
}
