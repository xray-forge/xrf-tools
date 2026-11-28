use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::layer::game_layer_context::GameLayerContext;

/// What a panel asked of the game in a build, run once the build is done.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GamePanelAsk {
  /// A console line, run as if the drawer entered it, so its answer or refusal shows in the drawer.
  Console(String),
}

impl GamePanelAsk {
  /// Runs it against `context`.
  pub(crate) fn run(self, context: &mut GameLayerContext<'_>) {
    match self {
      Self::Console(line) => {
        context.run_console(&line, GameConsoleAsker::Drawer);
      }
    }
  }
}
