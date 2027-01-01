use xrf_game_command::CommandArgumentError;
use xrf_game_presentation::{GameConsoleSource, GameLayerContext};

/// Request from a panel or the menu bar, run after the build.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GamePanelRequest {
  /// Console line run as a tool line; its answer shows in the drawer, or as a toast while the drawer is shut.
  Console(String),
}

impl GamePanelRequest {
  /// Returns a built `line` and clears `refusal`, or stores the line's refusal there and returns `None`.
  pub(crate) fn take_line(line: Result<String, CommandArgumentError>, refusal: &mut Option<String>) -> Option<String> {
    match line {
      Ok(line) => {
        *refusal = None;

        Some(line)
      }
      Err(error) => {
        *refusal = Some(error.to_string());

        None
      }
    }
  }

  /// Runs the request against `context`.
  pub(crate) fn run(self, context: &mut GameLayerContext<'_>) {
    match self {
      Self::Console(line) => {
        context.run_console(&line, GameConsoleSource::Tools);
      }
    }
  }
}
