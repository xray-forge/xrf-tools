use std::sync::Arc;

use xrf_game_console::{ConsoleCompletion, ConsoleRegistry, ConsoleReply};
use xrf_logging::LogLevels;

use crate::console::commands::game_alife_commands::GameAlifeCommands;
use crate::console::commands::game_attack_commands::GameAttackCommands;
use crate::console::commands::game_camera_commands::GameCameraCommands;
use crate::console::commands::game_draw_commands::GameDrawCommands;
use crate::console::commands::game_input_commands::GameInputCommands;
use crate::console::commands::game_inventory_commands::GameInventoryCommands;
use crate::console::commands::game_log_commands::GameLogCommands;
use crate::console::commands::game_loop_commands::GameLoopCommands;
use crate::console::commands::game_main_commands::GameMainCommands;
use crate::console::commands::game_movement_commands::GameMovementCommands;
use crate::console::commands::game_music_commands::GameMusicCommands;
use crate::console::commands::game_pace_commands::GamePaceCommands;
use crate::console::commands::game_panel_commands::GamePanelCommands;
use crate::console::commands::game_patrol_commands::GamePatrolCommands;
use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::commands::game_render_commands::GameRenderCommands;
use crate::console::commands::game_save_commands::GameSaveCommands;
use crate::console::commands::game_screenshot_commands::GameScreenshotCommands;
use crate::console::commands::game_settings_commands::GameSettingsCommands;
use crate::console::commands::game_state_commands::GameStateCommands;
use crate::console::commands::game_time_commands::GameTimeCommands;
use crate::console::commands::game_weapon_commands::GameWeaponCommands;
use crate::console::commands::game_weather_commands::GameWeatherCommands;
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Game console: commands plus the effects lines ask of play. Variables are the settings store's, which play lends per
/// line together with panels, window input and main thread times (`GameConsolePlay`) and the running game (`execute`);
/// the drawer and the bridge enter lines alike. Commands live in a `ConsoleRegistry`, the hook point for scripts,
/// filled by one registrar per system (`console/commands/`).
pub(crate) struct GameConsole {
  registry: ConsoleRegistry<GameConsoleFamily>,
  effects: Vec<GameConsoleEffect>,
}

impl GameConsole {
  /// Creates the console with the game's commands; log commands set `log_levels`, the process logger's.
  pub(crate) fn new(log_levels: Arc<LogLevels>) -> Self {
    let mut registry: ConsoleRegistry<GameConsoleFamily> = ConsoleRegistry::default();

    GamePlayCommands::register(&mut registry);
    GameSettingsCommands::register(&mut registry);
    GameMovementCommands::register(&mut registry);
    GameCameraCommands::register(&mut registry);
    GameInputCommands::register(&mut registry);
    GameAlifeCommands::register(&mut registry);
    GameTimeCommands::register(&mut registry);
    GamePatrolCommands::register(&mut registry);
    GameInventoryCommands::register(&mut registry);
    GameWeaponCommands::register(&mut registry);
    GameAttackCommands::register(&mut registry);
    GamePaceCommands::register(&mut registry);
    GameLoopCommands::register(&mut registry);
    GameMainCommands::register(&mut registry);
    GameRenderCommands::register(&mut registry);
    GameScreenshotCommands::register(&mut registry);
    GameSaveCommands::register(&mut registry);
    GamePanelCommands::register(&mut registry);
    GameDrawCommands::register(&mut registry);
    GameWeatherCommands::register(&mut registry);
    GameMusicCommands::register(&mut registry);
    GameStateCommands::register(&mut registry);
    GameLogCommands::register(&mut registry, log_levels);

    Self {
      registry,
      effects: Vec::new(),
    }
  }

  /// Runs line `text` against `play` and the running `game`, `None` while it opens; lines reading the game answer
  /// later.
  pub(crate) fn execute(
    &mut self,
    play: GameConsolePlay<'_>,
    game: Option<GameConsoleGame<'_>>,
    text: &str,
  ) -> ConsoleReply {
    self
      .registry
      .execute(&mut Self::lend(&mut self.effects, play, game), text)
  }

  /// Completes the name `line` starts, as Tab does, including settings paths from `play`; no game is needed.
  pub(crate) fn complete(&mut self, play: GameConsolePlay<'_>, line: &str) -> ConsoleCompletion {
    self.registry.complete(&Self::lend(&mut self.effects, play, None), line)
  }

  /// Lends one line `play` and `game`, collecting its effects in `effects`.
  fn lend<'a>(
    effects: &'a mut Vec<GameConsoleEffect>,
    play: GameConsolePlay<'a>,
    game: Option<GameConsoleGame<'a>>,
  ) -> GameConsoleState<'a> {
    let GameConsolePlay {
      settings,
      panels,
      window_input,
      main_times,
      flow,
      levels,
    } = play;

    GameConsoleState {
      settings,
      panels,
      window_input,
      main_times,
      flow,
      levels,
      effects,
      game,
    }
  }

  /// Takes the effects of lines run since the last take, in order.
  pub(crate) fn take_effects(&mut self) -> Vec<GameConsoleEffect> {
    std::mem::take(&mut self.effects)
  }
}
