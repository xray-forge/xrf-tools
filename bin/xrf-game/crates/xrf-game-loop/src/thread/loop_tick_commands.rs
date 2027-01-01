use std::sync::mpsc::Sender;

use crate::state::loop_state::LoopState;
use crate::thread::loop_answer::LoopAnswer;
use crate::thread::loop_reply::LoopReply;
use crate::thread::loop_sent_command::LoopSentCommand;

/// Commands of one tick with their reply channels and outcomes; emptied by each tick.
pub(crate) struct LoopTickCommands<S: LoopState> {
  pub(super) commands: Vec<S::Command>,
  replies: Vec<Option<Sender<LoopReply<S::Error>>>>,
  pub(super) outcomes: Vec<Result<(), S::Error>>,
}

impl<S: LoopState> Default for LoopTickCommands<S> {
  fn default() -> Self {
    Self {
      commands: Vec::new(),
      replies: Vec::new(),
      outcomes: Vec::new(),
    }
  }
}

impl<S: LoopState> LoopTickCommands<S> {
  /// Adds a command with its reply channel.
  pub(super) fn push(&mut self, LoopSentCommand { command, reply }: LoopSentCommand<S>) {
    self.commands.push(command);
    self.replies.push(reply);
  }

  /// Replies to each sender that listens with its command's outcome at `tick`, logs refusals, and clears both lists.
  pub(super) fn answer(&mut self, tick: u64) {
    for (reply, outcome) in self.replies.drain(..).zip(self.outcomes.drain(..)) {
      if let Err(refusal) = &outcome {
        log::info!("Game loop refused a command at tick {tick}: {refusal}");
      }

      // The sender may have stopped listening.
      if let Some(reply) = reply {
        let _ = reply.send(Ok(LoopAnswer { tick, outcome }));
      }
    }
  }
}
