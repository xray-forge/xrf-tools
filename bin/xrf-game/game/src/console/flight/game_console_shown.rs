use std::time::Instant;

use xrf_game_console::ConsoleAnswer;
use xrf_game_developer::DeveloperToast;

use crate::console::flight::game_console_asker::GameConsoleAsker;

/// A console line ready for the drawer: what was typed, who entered it, and its answer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameConsoleShown {
  pub text: String,
  pub asker: GameConsoleAsker,
  pub answer: ConsoleAnswer,
}

impl GameConsoleShown {
  /// Its toast at `now` where the developer's tools, the screenshot key or the takeover chord ran it, or a tools' key
  /// ran it and it failed: its answer's first line, or the line itself where the answer has none; none for a line the
  /// drawer or an agent entered, whose answers the drawer and the agent have.
  pub(crate) fn create_toast(&self, now: Instant) -> Option<DeveloperToast> {
    let is_toasted: bool = match self.asker {
      GameConsoleAsker::Tools | GameConsoleAsker::Screenshot | GameConsoleAsker::Takeover => true,
      GameConsoleAsker::Key => self.answer.is_failed,
      GameConsoleAsker::Drawer | GameConsoleAsker::Agent => false,
    };

    is_toasted.then(|| DeveloperToast {
      line: self.answer.lines.first().unwrap_or(&self.text).clone(),
      is_failed: self.answer.is_failed,
      at: now,
    })
  }
}
