use xrf_game_settings::GameSettingsStore;

use crate::developer::game_panels::GamePanels;
use crate::input::game_window_input::GameWindowInput;
use crate::timing::game_main_times::GameMainTimes;

/// Play state lent to each console line, with or without a game: settings store, open panels, window input and
/// read-only main thread times.
pub(crate) struct GameConsolePlay<'a> {
  pub settings: &'a mut GameSettingsStore,
  pub panels: &'a mut GamePanels,
  pub window_input: &'a mut GameWindowInput,
  pub main_times: &'a GameMainTimes,
}
