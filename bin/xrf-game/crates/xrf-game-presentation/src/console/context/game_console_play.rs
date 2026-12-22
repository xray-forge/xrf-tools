use xrf_game_server::{GameFlowStage, GameSaveFrame, GameServerSaves};
use xrf_game_settings::GameSettingsStore;

use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::input::game_window_input::GameWindowInput;
use crate::play::timing::game_main_times::GameMainTimes;

/// Play state lent to each console line, with or without a game: settings store, window input, what of the HUD shows,
/// the main thread's times, the flow stage, the levels a game can move to, the run's saves with the frame a save takes
/// as its thumbnail, and the run's level.
pub struct GameConsolePlay<'a> {
  pub(crate) settings: &'a mut GameSettingsStore,
  pub(crate) window_input: &'a mut GameWindowInput,
  pub(crate) hud_visibility: &'a GameHudVisibility,
  pub(crate) main_times: &'a GameMainTimes,
  pub(crate) flow: GameFlowStage,
  /// Whether a load runs, over a game played on included, lent on to the server's line.
  pub(crate) is_loading: bool,
  /// Game graph level names of the game running, in graph order; empty with none.
  pub(crate) levels: Vec<String>,
  /// The run's saves, lent on to the server's line; `None` for a run that keeps none.
  pub(crate) saves: Option<&'a GameServerSaves>,
  /// The frame a save the line writes takes as its thumbnail, lent on to the server's line;
  /// `None` where no line saves.
  pub(crate) frame: Option<GameSaveFrame>,
  /// Whether the run is a development one, which alone runs development commands.
  pub(crate) is_development: bool,
}
