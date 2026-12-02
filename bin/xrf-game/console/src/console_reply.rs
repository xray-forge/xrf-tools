use std::sync::mpsc::Receiver;
use std::time::Instant;

use crate::console_answer::ConsoleAnswer;
use crate::pending::Pending;

/// Reply to a line: an immediate answer, or a later one the caller polls with `try_answer` and never waits on.
#[derive(Debug)]
pub enum ConsoleReply {
  Now(ConsoleAnswer),
  Later(Pending<ConsoleAnswer>),
}

impl ConsoleReply {
  /// Answer when the replying side stopped without replying.
  pub const LOST: &'static str = "No answer came: what the line asked stopped before it replied";

  /// Creates a later answer from `reply`, described by `describe`; answers [`Self::LOST`] when nothing can reply.
  pub fn later<R: 'static>(reply: Receiver<R>, describe: impl FnOnce(R) -> ConsoleAnswer + 'static) -> Self {
    Self::Later(Pending::new(reply, describe, Self::LOST))
  }

  /// Returns the answer at `now` once available, polling and caching a later one; lost or late answers fail with their
  /// reason. `None` while waiting.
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
