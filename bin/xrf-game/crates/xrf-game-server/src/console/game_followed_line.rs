use std::task::Poll;
use std::time::Instant;

use xrf_game_console::{ConsoleAnswer, Pending};

/// Console line answered before the loop took its command, as while the game is paused. Its runner polls it, with no
/// deadline, until the command is taken or refused.
#[derive(Debug)]
pub struct GameFollowedLine {
  text: String,
  outcome: Pending<ConsoleAnswer>,
}

impl GameFollowedLine {
  /// Creates the followed line `text` with the pending `outcome` of its command.
  pub fn new(text: impl Into<String>, outcome: Pending<ConsoleAnswer>) -> Self {
    Self {
      text: text.into(),
      outcome,
    }
  }

  /// Returns the text of the line.
  pub fn get_text(&self) -> &str {
    &self.text
  }

  /// Polls the outcome at `now`. Ready holds the failed answer of a refusal, which is also logged as a warning, or
  /// `None` when the command was taken or the loop ended first. Do not poll again after Ready.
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
