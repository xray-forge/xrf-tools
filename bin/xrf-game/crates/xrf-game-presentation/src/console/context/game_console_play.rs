use xrf_game_settings::GameSettingsStore;

use crate::input::game_window_input::GameWindowInput;
use crate::play::game_flow_stage::GameFlowStage;
use crate::play::timing::game_main_times::GameMainTimes;

/// Play state lent to each console line, with or without a game: settings store, window input, the main thread's times,
/// the flow stage, the levels a game can move to and the run's level.
pub struct GameConsolePlay<'a> {
  pub(crate) settings: &'a mut GameSettingsStore,
  pub(crate) window_input: &'a mut GameWindowInput,
  pub(crate) main_times: &'a GameMainTimes,
  pub(crate) flow: GameFlowStage,
  /// Game graph level names of the game running, in graph order; empty with none.
  pub(crate) levels: Vec<String>,
  /// Whether the run is a development one, which alone runs development commands.
  pub(crate) is_development: bool,
}
