use xrf_game_command::CommandRefusal;

use crate::console::flight::game_console_source::GameConsoleSource;
use crate::layer::game_layer_context::GameLayerContext;

/// Ask from a panel or the menu bar, run after the build.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GamePanelAsk {
  /// Console line run as a tool line, its answer shown in the drawer and toasted while it is shut.
  Console(String),
}

impl GamePanelAsk {
  /// The built `line`, clearing `refusal`, the panel's refusal where it was given; none for a refused one, kept as
  /// `refusal` to show there.
  pub(crate) fn take_line(line: Result<String, CommandRefusal>, refusal: &mut Option<String>) -> Option<String> {
    match line {
      Ok(line) => {
        *refusal = None;

        Some(line)
      }
      Err(refused) => {
        *refusal = Some(refused.to_string());

        None
      }
    }
  }

  /// Runs the ask against `context`.
  pub(crate) fn run(self, context: &mut GameLayerContext<'_>) {
    match self {
      Self::Console(line) => {
        context.run_console(&line, GameConsoleSource::Tools);
      }
    }
  }
}
