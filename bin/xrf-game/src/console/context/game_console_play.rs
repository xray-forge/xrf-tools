use xrf_game_settings::GameSettingsStore;

use crate::developer::game_panels::GamePanels;
use crate::input::game_window_input::GameWindowInput;
use crate::run::game_flow_stage::GameFlowStage;
use crate::timing::game_main_times::GameMainTimes;

/// Play state lent to each console line, with or without a game: settings store, open panels, window input, read-only
/// main thread times, the flow stage and the levels a game can move to.
pub(crate) struct GameConsolePlay<'a> {
  pub settings: &'a mut GameSettingsStore,
  pub panels: &'a mut GamePanels,
  pub window_input: &'a mut GameWindowInput,
  pub main_times: &'a GameMainTimes,
  pub flow: GameFlowStage,
  /// Game graph level names of the game running, in graph order; empty with none.
  pub levels: Vec<String>,
}
