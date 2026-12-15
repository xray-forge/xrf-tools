//! The root's test fixtures: the console as the run assembles it, over the tools' fixtures (the extensions, their
//! panels, a line run against default lends, a saved screenshot) and presentation's, which it passes on.

use std::sync::Arc;

pub(crate) use xrf_game_presentation::fixtures::fixture_console::{
  ACTOR_VIEW, NOTHING_TOLD, lend_play, list_menu_lines, wait_line,
};
pub(crate) use xrf_game_presentation::fixtures::fixture_presentation::{StubView, temporary_directory, window_event};
use xrf_game_presentation::{GameConsole, GameScreenshotKind, GameScreenshotPlace};
pub(crate) use xrf_game_tools::fixtures::fixture_tools::{extensions, panels, run_line, run_values, screenshot_saved};
use xrf_logging::{LogFilter, LogLevels};

use crate::run::game_run::GameRun;

/// Creates the game console as the run assembles it, the tools' commands included, with log commands from the default
/// rules, installed nowhere.
pub(crate) fn console() -> GameConsole {
  GameRun::create_console(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// Screenshot a console line asked of play: kind and filing place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotAskedFixture {
  /// Picture content.
  pub kind: GameScreenshotKind,
  /// Filing place.
  pub place: GameScreenshotPlace,
}
