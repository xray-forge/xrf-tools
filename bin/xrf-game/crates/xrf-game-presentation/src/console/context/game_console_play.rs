use std::sync::Arc;

use xrf_game_server::{GameFlowStage, GameSaveFrame, GameServerSaves};
use xrf_game_settings::GameSettingsStore;

use crate::console::flight::game_console_source::GameConsoleSource;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::input::game_input_actions::GameInputActions;
use crate::input::game_window_input::GameWindowInput;
use crate::play::timing::game_main_times::GameMainTimes;

/// Play state lent to every console line, with or without a game.
pub struct GameConsolePlay<'a> {
  /// Source of the line, whose commands are sent as its `GameCommandSource`.
  pub(crate) source: GameConsoleSource,
  pub(crate) settings: &'a mut GameSettingsStore,
  pub(crate) window_input: &'a mut GameWindowInput,
  pub(crate) hud_visibility: Arc<GameHudVisibility>,
  pub(crate) main_times: &'a GameMainTimes,
  pub(crate) flow: GameFlowStage,
  /// Whether a load runs, also over a game being played.
  pub(crate) is_loading: bool,
  /// Levels of the running game's graph, in graph order; empty without a game.
  pub(crate) levels: Vec<String>,
  /// Actions that keys may be bound to: the game's own alone until the tree's definitions are read.
  pub(crate) actions: GameInputActions,
  /// Saves of the run, or `None` when it keeps none.
  pub(crate) saves: Option<&'a GameServerSaves>,
  /// Source of a new save's thumbnail, or `None` when no line can save.
  pub(crate) frame: Option<GameSaveFrame>,
  /// Whether this is a development run, the only kind that accepts development commands.
  pub(crate) is_development: bool,
}
