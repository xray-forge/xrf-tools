use std::sync::Arc;

use xrf_cache::AppCache;
use xrf_game_server::GameServer;
use xrf_game_settings::GameSettingsStore;

use crate::console::game_console::GameConsole;
use crate::input::game_window_input::GameWindowInput;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::run::game_run_context::GameRunContext;
use crate::screenshot::game_screenshot_taker::GameScreenshotTaker;

/// Parts the assembly hands to the layers' context, beside the window and the view it only lends.
pub struct GameLayerParts {
  /// Context of the run, which play keeps up to date.
  pub run: Arc<GameRunContext>,
  /// Caches the run opened; `None` when it runs without them.
  pub cache: Option<AppCache>,
  pub settings: GameSettingsStore,
  pub server: GameServer<GamePresentationLoad>,
  pub window_input: GameWindowInput,
  pub console: GameConsole,
  pub screenshot_taker: Box<dyn GameScreenshotTaker>,
}
