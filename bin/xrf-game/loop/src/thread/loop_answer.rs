use crate::state::loop_outcome::LoopOutcome;

/// How the loop answered a command sent with a reply: the tick that took it, and what the state made of it there.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoopAnswer<R> {
  /// The tick that took the command, the state's tick before that tick's step.
  pub tick: u64,
  /// Taken, or refused with the state's reason.
  pub outcome: LoopOutcome<R>,
}
