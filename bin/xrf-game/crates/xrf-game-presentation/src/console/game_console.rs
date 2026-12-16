use std::sync::Arc;

use xrf_game_command::{CommandSignature, CommandValues};
use xrf_game_console::{ConsoleCommand, ConsoleCommandInfo, ConsoleCompletion, ConsoleRegistry, ConsoleReply};
use xrf_game_server::{GameServerCommands, GameServerEffect, GameServerLine};
use xrf_logging::LogLevels;

use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::commands::input::game_input_commands::GameInputCommands;
use crate::console::commands::menu::game_menu_command::GameMenuCommand;
use crate::console::commands::music::game_music_commands::GameMusicCommands;
use crate::console::commands::screenshot::game_screenshot_commands::GameScreenshotCommands;
use crate::console::commands::settings::game_settings_commands::GameSettingsCommands;
use crate::console::commands::weather::game_weather_commands::GameWeatherCommands;
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::game_console_deferred::GameConsoleDeferred;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::play::game_flow_stage::GameFlowStage;

/// Game console: commands plus the effects lines ask of play, the server's and the work presentation's own lines leave
/// to it. Variables are the settings store's, which play lends per line together with window input and the extensions
/// the game is assembled with (`GameConsolePlay`) and the running game (`execute`); the drawer and the bridge enter
/// lines alike. Commands live in a `ConsoleRegistry`, the hook point for scripts: the server's (`GameServerCommands`)
/// wrapped, then the menu's and one registrar per system (`console/commands/`) and the assembly's for what it adds, the
/// tools' among them (`with_commands`).
pub struct GameConsole {
  registry: ConsoleRegistry<GameConsoleFamily>,
  /// Effects the server's lines ask of play.
  server_effects: Vec<GameServerEffect>,
  /// Work presentation's own lines leave to play.
  deferred: Vec<Box<dyn GameConsoleDeferred>>,
  /// The process logger's levels, which `log level` shows and sets.
  log_levels: Arc<LogLevels>,
}

impl GameConsole {
  /// Creates the console with the game's commands, the server's wrapped into presentation's; `log level` sets
  /// `log_levels`, the process logger's.
  pub fn new(log_levels: Arc<LogLevels>) -> Self {
    let mut registry: ConsoleRegistry<GameConsoleFamily> = GameServerCommands::create().wrap();

    registry.register(ConsoleCommand::of::<GameMenuCommand>());
    GameSettingsCommands::register(&mut registry);
    GameCameraCommands::register(&mut registry);
    GameInputCommands::register(&mut registry);
    GameScreenshotCommands::register(&mut registry);
    GameWeatherCommands::register(&mut registry);
    GameMusicCommands::register(&mut registry);

    Self {
      registry,
      server_effects: Vec::new(),
      deferred: Vec::new(),
      log_levels,
    }
  }

  /// Registers the commands `register` adds, as the assembly adds the tools'; a name registered again is overridden.
  pub fn with_commands(mut self, register: impl FnOnce(&mut ConsoleRegistry<GameConsoleFamily>)) -> Self {
    register(&mut self.registry);
    self
  }

  /// Every command a line runs, as declared, by whole name (`ConsoleRegistry::list_infos`), as the game describes its
  /// console.
  pub fn list_infos(&self) -> Vec<ConsoleCommandInfo> {
    self.registry.list_infos()
  }

  /// The signature of the command `name` runs by its whole name (`ConsoleRegistry::find_signature`), which a call's
  /// values are read against.
  pub fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    self.registry.find_signature(name)
  }

  /// Lists the registered commands by name, for tests to read what each declares.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn list_commands(&self) -> impl Iterator<Item = &ConsoleCommand<GameConsoleFamily>> {
    self.registry.list_commands()
  }

  /// Which builds hold the command line `text` runs, for tests to hold the lines the game sends to their builds.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn find_availability(&self, text: &str) -> Option<xrf_game_command::CommandAvailability> {
    self.registry.find_availability(text)
  }

  /// Runs line `text` against `play` and the running `game`, `None` while it opens; lines reading the game answer
  /// later.
  pub fn execute(&mut self, play: GameConsolePlay<'_>, game: Option<GameConsoleGame<'_>>, text: &str) -> ConsoleReply {
    self.registry.execute(
      &mut Self::lend(
        &mut self.server_effects,
        &mut self.deferred,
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
    self.registry.execute_values(
      &mut Self::lend(
        &mut self.server_effects,
        &mut self.deferred,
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
    self.registry.complete(
      &Self::lend(
        &mut self.server_effects,
        &mut self.deferred,
        &self.log_levels,
        play,
        None,
      ),
      line,
    )
  }

  /// Lends one line `play`, `game` and the logger's `log_levels`, collecting the server's effects in `server_effects`
  /// and presentation's work in `deferred`: the run's level, whether a game is played, its levels, the logger's levels
  /// and the game's simulation go to the server's line.
  fn lend<'a>(
    server_effects: &'a mut Vec<GameServerEffect>,
    deferred: &'a mut Vec<Box<dyn GameConsoleDeferred>>,
    log_levels: &'a LogLevels,
    play: GameConsolePlay<'a>,
    game: Option<GameConsoleGame<'a>>,
  ) -> GameConsoleState<'a> {
    let GameConsolePlay {
      settings,
      window_input,
      extensions,
      flow,
      levels,
      is_development,
    } = play;

    GameConsoleState {
      server: GameServerLine {
        game: game.as_ref().map(|game| game.server),
        is_development,
        is_played: flow == GameFlowStage::Playing,
        levels,
        log_levels,
        effects: server_effects,
      },
      settings,
      window_input,
      extensions,
      flow,
      deferred,
      game,
    }
  }

  /// Takes the effects the server's lines asked since the last take, in order.
  pub(crate) fn take_server_effects(&mut self) -> Vec<GameServerEffect> {
    std::mem::take(&mut self.server_effects)
  }

  /// Takes the work presentation's lines left since the last take, in order.
  pub(crate) fn take_deferred(&mut self) -> Vec<Box<dyn GameConsoleDeferred>> {
    std::mem::take(&mut self.deferred)
  }
}
