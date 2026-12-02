use crate::console::flight::game_console_source::GameConsoleSource;
use crate::layer::game_layer_context::GameLayerContext;

/// Ask from a panel or the menu bar, run after the build.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GamePanelAsk {
  /// Console line run as a tool line, its answer shown in the drawer and toasted while it is shut.
  Console(String),
}

impl GamePanelAsk {
  /// Runs the ask against `context`.
  pub(crate) fn run(self, context: &mut GameLayerContext<'_>) {
    match self {
      Self::Console(line) => {
        context.run_console(&line, GameConsoleSource::Tools);
      }
    }
  }
}
