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
use crate::screenshot::game_screenshot_request::GameScreenshotRequest;

/// Game console, which runs lines from the drawer, the bridge, keys and menus.
///
/// Its commands are presentation's and the server's (`create_registry`), optionally wrapped by the developer tools
/// (`GameConsoleTools`). Its variables are the settings, which play lends with each line (`GameConsolePlay`). Effects
/// and screenshots a line requests are kept until play takes them.
pub struct GameConsole {
  /// Commands the lines run on: presentation's registry, or the tools' wrapper of it.
  tools: Box<dyn GameConsoleTools>,
  /// Effects the server's lines request from play.
  server_effects: Vec<GameServerEffect>,
  /// Screenshots the lines request from play.
  screenshots: Vec<GameScreenshotRequest>,
  /// Levels of the process logger, which `log level` shows and sets.
  log_levels: Arc<LogLevels>,
}

impl GameConsole {
  /// Creates the console over `tools`, which is presentation's registry (`create_registry`) or the developer tools'
  /// wrapper.
  ///
  /// `log_levels` are the process logger's, for `log level`.
  pub fn new(log_levels: Arc<LogLevels>, tools: Box<dyn GameConsoleTools>) -> Self {
    Self {
      tools,
      server_effects: Vec::new(),
      screenshots: Vec::new(),
      log_levels,
    }
  }

  /// Creates the registry of the server's commands (`GameServerCommands`) and presentation's.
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

  /// Lists every command by whole name, as declared (`ConsoleRegistry::list_infos`).
  pub fn list_infos(&self) -> Vec<ConsoleCommandInfo> {
    self.tools.list_infos()
  }

  /// Returns the signature of the command with the whole name `name`, which a call's values are read against.
  pub fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    self.tools.find_signature(name)
  }

  /// Returns the kind of run that accepts the line `text`, for tests of the lines the game sends.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn find_availability(&self, text: &str) -> Option<xrf_game_command::CommandAvailability> {
    self.tools.find_availability(text)
  }

  /// Runs line `text` with `play` and the running `game`, which is `None` until it opens.
  ///
  /// A line that reads the game answers later.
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

  /// Runs command `name`, a verb by its whole name (`camera pose`), with `values`, as the bridge calls an exposed
  /// command.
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

  /// Completes the name `line` starts, as Tab does, including settings paths. No game is needed.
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

  /// Creates the state one line runs against from `play`, `game` and the console's own parts.
  fn lend<'a>(
    server_effects: &'a mut Vec<GameServerEffect>,
    screenshots: &'a mut Vec<GameScreenshotRequest>,
    log_levels: &'a LogLevels,
    play: GameConsolePlay<'a>,
    game: Option<GameConsoleGame<'a>>,
  ) -> GameConsoleState<'a> {
    let GameConsolePlay {
      source,
      settings,
      window_input,
      hud_visibility,
      main_times,
      flow,
      is_loading,
      levels,
      actions,
      saves,
      frame,
      is_development,
    } = play;

    GameConsoleState {
      server: GameServerLine {
        source: source.into(),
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
      actions,
      window_input,
      hud_visibility,
      main_times,
      flow,
      screenshots,
      game,
    }
  }

  /// Takes the effects the server's lines requested since the last call, in order.
  pub(crate) fn take_server_effects(&mut self) -> Vec<GameServerEffect> {
    std::mem::take(&mut self.server_effects)
  }

  /// Takes the screenshots lines requested since the last call, in order.
  pub(crate) fn take_screenshots(&mut self) -> Vec<GameScreenshotRequest> {
    std::mem::take(&mut self.screenshots)
  }
}
