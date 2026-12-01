use std::sync::Arc;

use xrf_game_console::{ConsoleCompletion, ConsoleRegistry, ConsoleReply};
use xrf_logging::LogLevels;

use crate::console::commands::game_alife_commands::GameAlifeCommands;
use crate::console::commands::game_camera_commands::GameCameraCommands;
use crate::console::commands::game_draw_commands::GameDrawCommands;
use crate::console::commands::game_input_commands::GameInputCommands;
use crate::console::commands::game_log_commands::GameLogCommands;
use crate::console::commands::game_loop_commands::GameLoopCommands;
use crate::console::commands::game_main_commands::GameMainCommands;
use crate::console::commands::game_movement_commands::GameMovementCommands;
use crate::console::commands::game_music_commands::GameMusicCommands;
use crate::console::commands::game_pace_commands::GamePaceCommands;
use crate::console::commands::game_panel_commands::GamePanelCommands;
use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::commands::game_render_commands::GameRenderCommands;
use crate::console::commands::game_screenshot_commands::GameScreenshotCommands;
use crate::console::commands::game_settings_commands::GameSettingsCommands;
use crate::console::commands::game_time_commands::GameTimeCommands;
use crate::console::commands::game_weather_commands::GameWeatherCommands;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::lent::game_console_game::GameConsoleGame;
use crate::console::lent::game_console_play::GameConsolePlay;

/// The game's console: its commands, and what the lines run since play last took them ask of play. Its variables are
/// the settings store's, which play owns and lends it for each line with the panels it holds open, the window's input
/// and the main thread's times (`GameConsolePlay`), and with what it lends of the running game, its loop and its
/// weather (`execute(play, game, line)`); a setting a line sets is set there, and play applies it as it applies any
/// change. The developer layer's drawer and the bridge enter lines alike.
///
/// Its commands are registered in its registry (`ConsoleRegistry::register`), the hook point where a script will add a
/// command or override one; the game's own are put there by one registrar a system (`console/commands/`), as each
/// system registers its hook points.
pub(crate) struct GameConsole {
  registry: ConsoleRegistry<GameConsoleFamily>,
  effects: Vec<GameConsoleEffect>,
}

impl GameConsole {
  /// The console with the game's own commands, each system's put in by its registrar, the log's commands setting
  /// `log_levels`, the process logger's.
  pub(crate) fn new(log_levels: Arc<LogLevels>) -> Self {
    let mut registry: ConsoleRegistry<GameConsoleFamily> = ConsoleRegistry::default();

    GamePlayCommands::register(&mut registry);
    GameSettingsCommands::register(&mut registry);
    GameMovementCommands::register(&mut registry);
    GameCameraCommands::register(&mut registry);
    GameInputCommands::register(&mut registry);
    GameAlifeCommands::register(&mut registry);
    GameTimeCommands::register(&mut registry);
    GamePaceCommands::register(&mut registry);
    GameLoopCommands::register(&mut registry);
    GameMainCommands::register(&mut registry);
    GameRenderCommands::register(&mut registry);
    GameScreenshotCommands::register(&mut registry);
    GamePanelCommands::register(&mut registry);
    GameDrawCommands::register(&mut registry);
    GameWeatherCommands::register(&mut registry);
    GameMusicCommands::register(&mut registry);
    GameLogCommands::register(&mut registry, log_levels);

    Self {
      registry,
      effects: Vec::new(),
    }
  }

  /// Runs the line `text` against what `play` lends it and `game`, what it is lent of the running game, none while it
  /// opens; a line that reads the game answers later.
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

  /// Completes the name `line` starts, as Tab does, the settings' paths `play` lends among the names; names alone, so
  /// it is lent no game.
  pub(crate) fn complete(&mut self, play: GameConsolePlay<'_>, line: &str) -> ConsoleCompletion {
    self.registry.complete(&Self::lend(&mut self.effects, play, None), line)
  }

  /// What one line runs against: what `play` lends it and `game`, its asks of play kept in `effects`.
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
    } = play;

    GameConsoleState {
      settings,
      panels,
      window_input,
      main_times,
      effects,
      game,
    }
  }

  /// What the lines run since the last take ask of the game, in order.
  pub(crate) fn take_effects(&mut self) -> Vec<GameConsoleEffect> {
    std::mem::take(&mut self.effects)
  }
}
