use std::task::Poll;
use std::time::Instant;

use xrf_game_console::{ConsoleAnswer, Pending};

/// Line answered before the loop took the command it sent ([`GameServerEffect::Follow`]), kept by its runner, polled
/// and never waited on, until the command is taken or refused, with no deadline, as a pause may last.
///
/// [`GameServerEffect::Follow`]: crate::GameServerEffect::Follow
#[derive(Debug)]
pub struct GameFollowedLine {
  text: String,
  outcome: Pending<ConsoleAnswer>,
}

impl GameFollowedLine {
  /// Follows line `text` until the `outcome` of its command comes.
  pub fn new(text: impl Into<String>, outcome: Pending<ConsoleAnswer>) -> Self {
    Self {
      text: text.into(),
      outcome,
    }
  }

  /// Returns the line as its runner was given it.
  pub fn get_text(&self) -> &str {
    &self.text
  }

  /// Polls the outcome at `now`. Ready, it is followed no more: with the failed answer of a refusal, warned of in the
  /// log here, or with nothing where the command was taken or the loop ended first. Do not poll after.
  pub fn poll(&mut self, now: Instant) -> Poll<Option<ConsoleAnswer>> {
    let Some(outcome) = self.outcome.try_take(now) else {
      return Poll::Pending;
    };
    let refusal: Option<ConsoleAnswer> = outcome.ok().filter(|answer| answer.is_failed);

    if let Some(refusal) = &refusal {
      log::warn!("Console line '{}': {}", self.text, refusal.lines.join("; "));
    }

    Poll::Ready(refusal)
  }
}
