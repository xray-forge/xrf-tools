/// Answer to a command a tick took: the tick and the outcome.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoopAnswer<R> {
  /// Tick that took the command, before that tick's step.
  pub tick: u64,
  /// The state's reason when it refused the command, which then changed nothing.
  pub outcome: Result<(), R>,
}
