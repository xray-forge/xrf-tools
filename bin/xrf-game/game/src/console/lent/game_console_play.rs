use xrf_game_settings::GameSettingsStore;

use crate::developer::game_panels::GamePanels;
use crate::input::game_window_input::GameWindowInput;
use crate::timing::game_main_times::GameMainTimes;

/// What play lends a console line for that line, whether a game runs or not: the settings store, whose settings are
/// the console's variables; the developer layer's panels it holds open; whether the window's own input plays; and what
/// the main thread's work costs, read and never written by a line.
pub(crate) struct GameConsolePlay<'a> {
  pub settings: &'a mut GameSettingsStore,
  pub panels: &'a mut GamePanels,
  pub window_input: &'a mut GameWindowInput,
  pub main_times: &'a GameMainTimes,
}
