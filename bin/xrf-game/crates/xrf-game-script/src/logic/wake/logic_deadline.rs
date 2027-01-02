use crate::logic::wake::logic_clock::LogicClock;

/// End of a wait on one clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LogicDeadline {
  pub(crate) clock: LogicClock,
  /// Tick, or game milliseconds, as the clock counts.
  pub(crate) at: u64,
}
