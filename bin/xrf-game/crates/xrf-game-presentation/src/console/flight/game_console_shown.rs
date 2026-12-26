use std::time::Instant;

use xrf_game_console::ConsoleAnswer;
use xrf_game_overlay::OverlayToast;

use crate::console::flight::game_console_source::GameConsoleSource;

/// Answered console line, ready for the drawer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameConsoleShown {
  pub text: String,
  pub source: GameConsoleSource,
  pub answer: ConsoleAnswer,
}

impl GameConsoleShown {
  /// Creates the line's toast at `now`, with the first line of its answer or else its own text.
  ///
  /// Lines of the tools and of the screenshot, quick save and load, and takeover keys always make one. Other key and
  /// menu lines make one only on failure, and drawer and agent lines none.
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
