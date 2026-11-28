use std::fmt;
use std::sync::mpsc::{Receiver, TryRecvError};

use crate::console_answer::ConsoleAnswer;

/// An answer that comes later than its line: what the line asked replies on a channel, from another thread or later on
/// this one, and the reply is described as the console's lines where it is taken, on the thread running the console.
/// It is polled, never waited on; once nothing can reply any more it answers that no answer came.
pub struct ConsolePending {
  take: Box<dyn FnMut() -> Option<ConsoleAnswer>>,
}

impl ConsolePending {
  /// What a line answers once what it asked can no longer reply.
  pub const LOST: &'static str = "No answer came: what the line asked stopped before it replied";

  /// Awaits `reply`, described by `describe` once it comes.
  pub fn new<R: 'static>(reply: Receiver<R>, describe: fn(R) -> ConsoleAnswer) -> Self {
    Self {
      take: Box::new(move || match reply.try_recv() {
        Ok(report) => Some(describe(report)),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(ConsoleAnswer::fail(Self::LOST)),
      }),
    }
  }

  /// The answer, once it came or can no longer come; none while it is still awaited. It answers once: poll it no more
  /// after that.
  pub fn try_take(&mut self) -> Option<ConsoleAnswer> {
    (self.take)()
  }
}

impl fmt::Debug for ConsolePending {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.debug_struct("ConsolePending").finish_non_exhaustive()
  }
}
