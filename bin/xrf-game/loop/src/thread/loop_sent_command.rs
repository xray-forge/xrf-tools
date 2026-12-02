use std::sync::mpsc::Sender;

use crate::state::loop_state::LoopState;
use crate::thread::loop_answer::LoopAnswer;

/// Command on its way to the loop thread, with an optional reply channel. Player commands, many per second, carry none.
pub(crate) struct LoopSentCommand<S: LoopState> {
  pub command: S::Command,
  pub reply: Option<Sender<LoopAnswer<S::Refusal>>>,
}
