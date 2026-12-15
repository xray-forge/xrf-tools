use xrf_game_settings::GameSettingsStore;

use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::run::game_flow_stage::GameFlowStage;

/// Play state lent to each console line, with or without a game: settings store, window input, the extensions the game
/// is assembled with (the tools' state), the flow stage and the levels a game can move to.
pub(crate) struct GameConsolePlay<'a> {
  pub settings: &'a mut GameSettingsStore,
  pub window_input: &'a mut GameWindowInput,
  pub extensions: &'a mut GameExtensions,
  pub flow: GameFlowStage,
  /// Game graph level names of the game running, in graph order; empty with none.
  pub levels: Vec<String>,
}
