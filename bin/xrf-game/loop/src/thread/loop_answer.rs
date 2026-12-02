use crate::state::loop_outcome::LoopOutcome;

/// Reply to a command sent with `send_answered`: the taking tick and the outcome.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoopAnswer<R> {
  /// Tick that took the command, before that tick's step.
  pub tick: u64,
  /// Taken, or refused with the state's reason.
  pub outcome: LoopOutcome<R>,
}
