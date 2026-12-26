/// Result of a wait on the render thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderWait {
  /// The thread answered in time.
  Answered,
  /// No thread was running, so there was nothing to wait for.
  NotRunning,
  /// The thread dropped the question: it ended first, or an attach sent after a stop kept it running.
  Unanswered,
  /// No answer came in time.
  TimedOut,
}
