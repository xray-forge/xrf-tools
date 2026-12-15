use xrf_game_settings::GameSettingsStore;

use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::run::game_flow_stage::GameFlowStage;

/// Play state lent to each console line, with or without a game: settings store, window input, the extensions the game
/// is assembled with (the tools' state), the flow stage, the levels a game can move to and the run's level.
pub(crate) struct GameConsolePlay<'a> {
  pub settings: &'a mut GameSettingsStore,
  pub window_input: &'a mut GameWindowInput,
  pub extensions: &'a mut GameExtensions,
  pub flow: GameFlowStage,
  /// Game graph level names of the game running, in graph order; empty with none.
  pub levels: Vec<String>,
  /// Whether the run is a development one, which alone runs development commands.
  pub is_development: bool,
}
