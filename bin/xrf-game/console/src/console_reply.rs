use crate::console_answer::ConsoleAnswer;
use crate::console_pending::ConsolePending;

/// What a line is answered with: its answer at once, or one that comes later, which whoever ran the line polls
/// (`ConsolePending::try_take`) and never waits on.
#[derive(Debug)]
pub enum ConsoleReply {
  Now(ConsoleAnswer),
  Later(ConsolePending),
}

impl ConsoleReply {
  /// The answer once it is here, polling one that comes later and keeping it from then; none while it is awaited.
  pub fn try_answer(&mut self) -> Option<&ConsoleAnswer> {
    if let Self::Later(pending) = self
      && let Some(answer) = pending.try_take()
    {
      *self = Self::Now(answer);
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
