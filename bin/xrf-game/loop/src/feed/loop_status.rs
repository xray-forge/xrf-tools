/// Whether the loop steps, so presentation can stop on a dead loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoopStatus {
  Running,
  /// A step faulted or the thread panicked; the loop stopped at `tick`.
  Faulted {
    tick: u64,
    message: String,
  },
  /// The loop was stopped, as dropping it does.
  Stopped,
}
