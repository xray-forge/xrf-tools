use std::sync::Arc;

use xrf_game_command::{CommandSignature, CommandValues};
use xrf_game_console::{ConsoleCommand, ConsoleCommandInfo, ConsoleCompletion, ConsoleRegistry, ConsoleReply};
use xrf_game_server::{GameFlowStage, GameServerCommands, GameServerEffect, GameServerLine};
use xrf_logging::LogLevels;

use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::commands::hud::game_hud_commands::GameHudCommands;
use crate::console::commands::input::game_input_commands::GameInputCommands;
use crate::console::commands::menu::game_menu_command::GameMenuCommand;
use crate::console::commands::music::game_music_commands::GameMusicCommands;
use crate::console::commands::screenshot::game_screenshot_commands::GameScreenshotCommands;
use crate::console::commands::settings::game_settings_commands::GameSettingsCommands;
use crate::console::commands::weather::game_weather_commands::GameWeatherCommands;
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_tools::GameConsoleTools;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;

/// Game console: the commands its lines run on, plus what lines ask of play, the server's effects and the
/// screenshots. Variables are the settings store's, which play lends per line together with window input and the main
/// thread's times (`GameConsolePlay`) and the running game (`execute`); the drawer and the bridge enter lines alike.
/// Commands live in a `ConsoleRegistry`: presentation's (`create_registry`), the server's wrapped among them, run as
/// they are or wrapped by the tools the game is assembled with, who lend each line their own state
/// (`GameConsoleTools`).
pub struct GameConsole {
  /// The commands lines run on: presentation's registry, or the tools' wrapping it.
  tools: Box<dyn GameConsoleTools>,
  /// Effects the server's lines ask of play.
  server_effects: Vec<GameServerEffect>,
  /// Screenshots lines ask of play.
  screenshots: Vec<GameScreenshotAsk>,
  /// The process logger's levels, which `log level` shows and sets.
  log_levels: Arc<LogLevels>,
}

impl GameConsole {
  /// Creates the console running its lines on `tools`: presentation's registry alone (`create_registry`), or the
  /// developer tools' wrapping it; `log level` sets `log_levels`, the process logger's.
  pub fn new(log_levels: Arc<LogLevels>, tools: Box<dyn GameConsoleTools>) -> Self {
    Self {
      tools,
      server_effects: Vec::new(),
      screenshots: Vec::new(),
      log_levels,
    }
  }

  /// Creates presentation's commands: the server's (`GameServerCommands`) wrapped, then the menu's and one registrar
  /// per system (`console/commands/`).
  pub fn create_registry() -> ConsoleRegistry<GameConsoleFamily> {
    let mut registry: ConsoleRegistry<GameConsoleFamily> = GameServerCommands::create().wrap();

    registry.register(ConsoleCommand::of::<GameMenuCommand>());
    GameSettingsCommands::register(&mut registry);
    GameCameraCommands::register(&mut registry);
    GameHudCommands::register(&mut registry);
    GameInputCommands::register(&mut registry);
    GameScreenshotCommands::register(&mut registry);
    GameWeatherCommands::register(&mut registry);
    GameMusicCommands::register(&mut registry);

    registry
  }

  /// Every command a line runs, as declared, by whole name (`ConsoleRegistry::list_infos`), as the game describes its
  /// console.
  pub fn list_infos(&self) -> Vec<ConsoleCommandInfo> {
    self.tools.list_infos()
  }

  /// The signature of the command `name` runs by its whole name (`ConsoleRegistry::find_signature`), which a call's
  /// values are read against.
  pub fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    self.tools.find_signature(name)
  }

  /// Which builds hold the command line `text` runs, for tests to hold the lines the game sends to their builds.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn find_availability(&self, text: &str) -> Option<xrf_game_command::CommandAvailability> {
    self.tools.find_availability(text)
  }

  /// Runs line `text` against `play` and the running `game`, `None` while it opens; lines reading the game answer
  /// later.
  pub fn execute(&mut self, play: GameConsolePlay<'_>, game: Option<GameConsoleGame<'_>>, text: &str) -> ConsoleReply {
    self.tools.execute(
      Self::lend(
        &mut self.server_effects,
        &mut self.screenshots,
        &self.log_levels,
        play,
        game,
      ),
      text,
    )
  }

  /// Runs command `name`, a group's verb by its whole name (`camera pose`), with `values` against `play` and the
  /// running `game`, `None` while it opens, as the bridge calls an exposed command: no line between.
  pub(crate) fn execute_values(
    &mut self,
    play: GameConsolePlay<'_>,
    game: Option<GameConsoleGame<'_>>,
    name: &str,
    values: &CommandValues,
  ) -> ConsoleReply {
    self.tools.execute_values(
      Self::lend(
        &mut self.server_effects,
        &mut self.screenshots,
        &self.log_levels,
        play,
        game,
      ),
      name,
      values,
    )
  }

  /// Completes the name `line` starts, as Tab does, including settings paths from `play`; no game is needed.
  pub(crate) fn complete(&mut self, play: GameConsolePlay<'_>, line: &str) -> ConsoleCompletion {
    self.tools.complete(
      Self::lend(
        &mut self.server_effects,
        &mut self.screenshots,
        &self.log_levels,
        play,
        None,
      ),
      line,
    )
  }

  /// Lends one line `play`, `game` and the logger's `log_levels`, collecting the server's effects in `server_effects`
  /// and the shots asked in `screenshots`: the run's level, whether a game is played, its levels, the run's saves with
  /// a save's frame, the logger's levels and the game's simulation go to the server's line.
  fn lend<'a>(
    server_effects: &'a mut Vec<GameServerEffect>,
    screenshots: &'a mut Vec<GameScreenshotAsk>,
    log_levels: &'a LogLevels,
    play: GameConsolePlay<'a>,
    game: Option<GameConsoleGame<'a>>,
  ) -> GameConsoleState<'a> {
    let GameConsolePlay {
      settings,
      window_input,
      hud_visibility,
      main_times,
      flow,
      is_loading,
      levels,
      saves,
      frame,
      is_development,
    } = play;

    GameConsoleState {
      server: GameServerLine {
        game: game.as_ref().map(|game| game.server),
        saves,
        frame,
        is_development,
        is_played: flow == GameFlowStage::Playing,
        is_loading,
        levels,
        log_levels,
        effects: server_effects,
      },
      settings,
      window_input,
      hud_visibility,
      main_times,
      flow,
      screenshots,
      game,
    }
  }

  /// Takes the effects the server's lines asked since the last take, in order.
  pub(crate) fn take_server_effects(&mut self) -> Vec<GameServerEffect> {
    std::mem::take(&mut self.server_effects)
  }

  /// Takes the screenshots lines asked since the last take, in order.
  pub(crate) fn take_screenshots(&mut self) -> Vec<GameScreenshotAsk> {
    std::mem::take(&mut self.screenshots)
  }
}
