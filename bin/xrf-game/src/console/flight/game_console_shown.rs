use std::time::Instant;

use xrf_game_console::ConsoleAnswer;
use xrf_game_overlay::OverlayToast;

use crate::console::flight::game_console_source::GameConsoleSource;

/// Console line ready for the drawer: text, source and answer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameConsoleShown {
  pub text: String,
  pub source: GameConsoleSource,
  pub answer: ConsoleAnswer,
}

impl GameConsoleShown {
  /// Creates the toast at `now` for lines from tools, the screenshot key or the takeover chord, or failed tool key
  /// lines: the answer's first line, else the line. `None` for drawer and agent lines.
  pub(crate) fn create_toast(&self, now: Instant) -> Option<OverlayToast> {
    let is_toasted: bool = match self.source {
      GameConsoleSource::Tools
      | GameConsoleSource::Screenshot
      | GameConsoleSource::Save
      | GameConsoleSource::Takeover => true,
      GameConsoleSource::Key | GameConsoleSource::Menu => self.answer.is_failed,
      GameConsoleSource::Drawer | GameConsoleSource::Agent => false,
    };

    is_toasted.then(|| OverlayToast {
      line: self.answer.lines.first().unwrap_or(&self.text).clone(),
      is_failed: self.answer.is_failed,
      at: now,
    })
  }
}
