use std::time::Instant;

use xrf_game_console::ConsoleAnswer;
use xrf_game_developer::DeveloperToast;

use crate::console::flight::game_console_asker::GameConsoleAsker;

/// Console line ready for the drawer: text, asker and answer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameConsoleShown {
  pub text: String,
  pub asker: GameConsoleAsker,
  pub answer: ConsoleAnswer,
}

impl GameConsoleShown {
  /// Creates the toast at `now` for lines from tools, the screenshot key or the takeover chord, or failed tool key
  /// lines: the answer's first line, else the line. `None` for drawer and agent lines.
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
