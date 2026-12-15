use std::sync::Arc;

use xrf_game_command::{CommandSignature, CommandValues};
use xrf_game_console::{ConsoleCommandInfo, ConsoleCompletion, ConsoleRegistry, ConsoleReply};
use xrf_logging::LogLevels;

use crate::console::commands::alife::game_alife_commands::GameAlifeCommands;
use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::commands::input::game_input_commands::GameInputCommands;
use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::commands::log::game_log_commands::GameLogCommands;
use crate::console::commands::movement::game_movement_commands::GameMovementCommands;
use crate::console::commands::music::game_music_commands::GameMusicCommands;
use crate::console::commands::pace::game_pace_commands::GamePaceCommands;
use crate::console::commands::patrol::game_patrol_commands::GamePatrolCommands;
use crate::console::commands::play::game_play_commands::GamePlayCommands;
use crate::console::commands::rules::game_rules_commands::GameRulesCommands;
use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::commands::screenshot::game_screenshot_commands::GameScreenshotCommands;
use crate::console::commands::settings::game_settings_commands::GameSettingsCommands;
use crate::console::commands::state::game_state_commands::GameStateCommands;
use crate::console::commands::time::game_time_commands::GameTimeCommands;
use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::commands::weather::game_weather_commands::GameWeatherCommands;
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Game console: commands plus the effects lines ask of play. Variables are the settings store's, which play lends per
/// line together with window input and the extensions the game is assembled with (`GameConsolePlay`) and the running
/// game (`execute`); the drawer and the bridge enter lines alike. Commands live in a `ConsoleRegistry`, the hook point
/// for scripts, filled by one registrar per system (`console/commands/`) and by the assembly's for what it adds, the
/// tools' among them (`with_commands`).
pub(crate) struct GameConsole {
  registry: ConsoleRegistry<GameConsoleFamily>,
  effects: Vec<GameConsoleEffect>,
  /// The process logger's levels, which `log level` shows and sets.
  log_levels: Arc<LogLevels>,
}

impl GameConsole {
  /// Creates the console with the game's commands; `log level` sets `log_levels`, the process logger's.
  pub(crate) fn new(log_levels: Arc<LogLevels>) -> Self {
    let mut registry: ConsoleRegistry<GameConsoleFamily> = ConsoleRegistry::default();

    GamePlayCommands::register(&mut registry);
    GameRulesCommands::register(&mut registry);
    GameSettingsCommands::register(&mut registry);
    GameMovementCommands::register(&mut registry);
    GameCameraCommands::register(&mut registry);
    GameInputCommands::register(&mut registry);
    GameAlifeCommands::register(&mut registry);
    GameTimeCommands::register(&mut registry);
    GamePatrolCommands::register(&mut registry);
    GameInventoryCommands::register(&mut registry);
    GameWeaponCommands::register(&mut registry);
    GamePaceCommands::register(&mut registry);
    GameSaveCommands::register(&mut registry);
    GameScreenshotCommands::register(&mut registry);
    GameWeatherCommands::register(&mut registry);
    GameMusicCommands::register(&mut registry);
    GameStateCommands::register(&mut registry);
    GameLogCommands::register(&mut registry);

    Self {
      registry,
      effects: Vec::new(),
      log_levels,
    }
  }

  /// Registers the commands `register` adds, as the assembly adds the tools'; a name registered again is overridden.
  pub(crate) fn with_commands(mut self, register: impl FnOnce(&mut ConsoleRegistry<GameConsoleFamily>)) -> Self {
    register(&mut self.registry);
    self
  }

  /// Every command a line runs, as declared, by whole name (`ConsoleRegistry::list_infos`), as the game describes its
  /// console.
  pub(crate) fn list_infos(&self) -> Vec<ConsoleCommandInfo> {
    self.registry.list_infos()
  }

  /// The signature of the command `name` runs by its whole name (`ConsoleRegistry::find_signature`), which a call's
  /// values are read against.
  pub(crate) fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    self.registry.find_signature(name)
  }

  /// Lists the registered commands by name, for tests to read what each declares.
  #[cfg(test)]
  pub(crate) fn list_commands(&self) -> impl Iterator<Item = &xrf_game_console::ConsoleCommand<GameConsoleFamily>> {
    self.registry.list_commands()
  }

  /// Which builds hold the command line `text` runs, for tests to hold the lines the game sends to their builds.
  #[cfg(test)]
  pub(crate) fn find_availability(&self, text: &str) -> Option<xrf_game_command::CommandAvailability> {
    self.registry.find_availability(text)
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
      .execute(&mut Self::lend(&mut self.effects, &self.log_levels, play, game), text)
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
      &mut Self::lend(&mut self.effects, &self.log_levels, play, game),
      name,
      values,
    )
  }

  /// Completes the name `line` starts, as Tab does, including settings paths from `play`; no game is needed.
  pub(crate) fn complete(&mut self, play: GameConsolePlay<'_>, line: &str) -> ConsoleCompletion {
    self
      .registry
      .complete(&Self::lend(&mut self.effects, &self.log_levels, play, None), line)
  }

  /// Lends one line `play`, `game` and the logger's `log_levels`, collecting its effects in `effects`.
  fn lend<'a>(
    effects: &'a mut Vec<GameConsoleEffect>,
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
      settings,
      window_input,
      extensions,
      flow,
      levels,
      is_development,
      effects,
      log_levels,
      game,
    }
  }

  /// Takes the effects of lines run since the last take, in order.
  pub(crate) fn take_effects(&mut self) -> Vec<GameConsoleEffect> {
    std::mem::take(&mut self.effects)
  }
}
