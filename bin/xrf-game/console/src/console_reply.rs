use std::sync::mpsc::Receiver;
use std::time::Instant;

use crate::console_answer::ConsoleAnswer;
use crate::pending::Pending;

/// What a line is answered with: its answer at once, or one that comes later, which whoever ran the line polls
/// (`try_answer`) and never waits on.
#[derive(Debug)]
pub enum ConsoleReply {
  Now(ConsoleAnswer),
  Later(Pending<ConsoleAnswer>),
}

impl ConsoleReply {
  /// What a line answers once what it asked can no longer reply.
  pub const LOST: &'static str = "No answer came: what the line asked stopped before it replied";

  /// An answer that comes later on `reply`, described by `describe` once it comes, and answering [`Self::LOST`] once
  /// nothing can reply.
  pub fn later<R: 'static>(reply: Receiver<R>, describe: impl FnOnce(R) -> ConsoleAnswer + 'static) -> Self {
    Self::Later(Pending::new(reply, describe, Self::LOST))
  }

  /// The answer once it is here at `now`, polling one that comes later and keeping it from then, a lost or late one
  /// answered as failed for its reason; none while it is awaited.
  pub fn try_answer(&mut self, now: Instant) -> Option<&ConsoleAnswer> {
    if let Self::Later(pending) = self
      && let Some(answer) = pending.try_take(now)
    {
      *self = Self::Now(answer.unwrap_or_else(ConsoleAnswer::fail));
    }

    match self {
      Self::Now(answer) => Some(answer),
      Self::Later(_) => None,
    }
  }
}

impl From<ConsoleAnswer> for ConsoleReply {
  fn from(answer: ConsoleAnswer) -> Self {
    Self::Now(answer)
  }
}
