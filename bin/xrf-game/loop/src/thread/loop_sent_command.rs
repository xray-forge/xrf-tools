use std::sync::mpsc::Sender;

use crate::state::loop_state::LoopState;
use crate::thread::loop_answer::LoopAnswer;

/// A command on its way to the loop's thread, and where the tick that takes it answers, none where its sender does not
/// listen: the player's own commands, many a second, carry none and cost nothing more for the answers others wait on.
pub(crate) struct LoopSentCommand<S: LoopState> {
  pub command: S::Command,
  pub reply: Option<Sender<LoopAnswer<S::Refusal>>>,
}
