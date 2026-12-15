use std::any::Any;
use std::fmt::Display;
use std::path::Path;
use std::sync::Mutex;

use xrf_game_command::CommandDeclaration;
use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleReply, ConsoleValue, ConsoleVariable, Pending};
use xrf_game_loop::{GameLoop, LoopAnswer, LoopError, LoopOutcome};
use xrf_game_settings::{GameSettingEntry, GameSettingHelp, GameSettingsStore};
use xrf_game_state::{GameCommand, GameError, GameState};
use xrf_logging::LogLevels;

use crate::console::commands::play::game_travel_command::GameTravelCommand;
use crate::console::commands::settings::game_bind_command::GameBindCommand;
use crate::console::commands::settings::game_settings_list_command::{
  GameSettingsListArguments, GameSettingsListCommand,
};
use crate::console::context::game_console_camera::GameConsoleCamera;
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_pace::GameConsolePace;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::input::game_action::GameAction;
use crate::input::game_bindings::GameBindings;
use crate::input::game_key_names::GameKeyNames;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::play::game_flow_stage::GameFlowStage;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::game_read::GameRead;
use crate::render::game_frame_times::GameFrameTimes;

/// State one console line runs against: the settings store (the console's variables), window input, the extensions the
/// game is assembled with (the tools' state), the flow stage, the levels a game can move to, the run's level, the
/// effects queue, the process logger's levels and the lent running game (loop, weather, view), absent while it opens.
pub struct GameConsoleState<'a> {
  pub(crate) settings: &'a mut GameSettingsStore,
  pub(crate) window_input: &'a mut GameWindowInput,
  pub(crate) extensions: &'a mut GameExtensions,
  pub(crate) flow: GameFlowStage,
  /// Game graph level names of the game running; empty with none.
  pub(crate) levels: Vec<String>,
  /// Whether the run is a development one, in the menu as in a game: development commands run only then.
  pub(crate) is_development: bool,
  pub(crate) effects: &'a mut Vec<GameConsoleEffect>,
  pub(crate) log_levels: &'a LogLevels,
  pub(crate) game: Option<GameConsoleGame<'a>>,
}

impl GameConsoleState<'_> {
  /// Settings group read only when the window opens.
  const WINDOW_GROUP: &'static str = "window.";

  /// Note on when a window setting takes effect.
  const WINDOW_NEXT_START: &'static str = "The window takes it the next time the game starts";

  /// Answer to game reads while no game runs, also shown by panels for such controls.
  pub const NO_GAME: &'static str = "No game runs: wait for the one opening, or start one with 'start <spawn>'";

  /// Answer to a command acting for the player, its owner unnamed, while no game runs to have one.
  pub const NO_PLAYER: &'static str = "No game runs, so there is no player to act for";

  /// Answers that `command` is not built in: the game was assembled without the extension it runs on.
  pub fn describe_not_built_in(command: &str) -> ConsoleAnswer {
    ConsoleAnswer::fail(format!("'{command}' is not built in this game"))
  }

  /// Returns the extension of type `T` the game is assembled with; `None` where it was assembled without it.
  pub fn find_extension<T: Any>(&self) -> Option<&T> {
    self.extensions.get::<T>()
  }

  /// Returns the extension of type `T` the game is assembled with, to change; `None` where it was assembled without it.
  pub fn find_extension_mut<T: Any>(&mut self) -> Option<&mut T> {
    self.extensions.get_mut::<T>()
  }

  /// Runs `act` on the extension of type `T` that `command` runs on, or answers that `command` is not built in.
  pub fn with_extension<T: Any, R: From<ConsoleAnswer>>(&mut self, command: &str, act: impl FnOnce(&mut T) -> R) -> R {
    match self.find_extension_mut::<T>() {
      Some(extension) => act(extension),
      None => Self::describe_not_built_in(command).into(),
    }
  }

  /// Asks the running game `read`, answered once the loop reads it between ticks and wakes the main thread; at once
  /// when no game runs.
  pub fn ask<Q: GameRead>(&self, read: Q) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    ConsoleReply::Later(read.ask(game, Q::describe, ConsoleReply::LOST))
  }

  /// Sends `command` to the loop, answering `done` once its tick takes it or `Not taken: <why>` when the state refuses.
  /// Refused at once with no game or when the loop refuses (`GameLoop::send`: replay or stopped). While paused it
  /// answers `done` at once with a note, leaving a later refusal to the log.
  pub(crate) fn send(&self, command: GameCommand, done: &str) -> ConsoleReply {
    let done: String = String::from(done);

    self.send_taken(command, move |_| ConsoleAnswer::succeed(vec![done]))
  }

  /// Sends `command` as [`Self::send`] does, answering `taken` of the tick that took it, or of none at once while
  /// paused, where the next step takes it, its lines then closed by a note.
  pub(crate) fn send_taken(
    &self,
    command: GameCommand,
    taken: impl FnOnce(Option<u64>) -> ConsoleAnswer + 'static,
  ) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    if game.get_snapshots().is_paused() {
      return ConsoleReply::Now(match game.send(command) {
        Ok(()) => {
          let mut answer: ConsoleAnswer = taken(None);

          answer.lines.push(String::from(GameConsolePace::TAKEN_LATER));

          answer
        }
        Err(refusal) => ConsoleAnswer::fail(Self::describe_not_taken(refusal)),
      });
    }

    match game.send_answered(command) {
      Ok(answer) => {
        ConsoleReply::Later(Pending::new(
          answer,
          move |answer: LoopAnswer<GameError>| match answer.outcome {
            LoopOutcome::Taken => taken(Some(answer.tick)),
            LoopOutcome::Refused(refusal) => ConsoleAnswer::fail(Self::describe_not_taken(refusal)),
          },
          // The loop stopped before the tick that would have taken it.
          Self::describe_not_taken(LoopError::Stopped),
        ))
      }
      Err(refusal) => ConsoleReply::Now(ConsoleAnswer::fail(Self::describe_not_taken(refusal))),
    }
  }

  /// Describes a command refusal.
  fn describe_not_taken(refusal: impl Display) -> String {
    format!("Not taken: {refusal}")
  }

  /// Runs `act` on the running game's pace, or answers that no game runs.
  pub(crate) fn with_pace(&self, act: impl FnOnce(&GameConsolePace<'_>) -> ConsoleReply) -> ConsoleReply {
    match self.get_loop() {
      Some(game_loop) => act(&GameConsolePace { game_loop }),
      None => ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME)),
    }
  }

  /// Runs `act` on what the view follows, answering now or later, or answers that no game runs.
  pub(crate) fn with_camera<R: Into<ConsoleReply>>(
    &self,
    act: impl FnOnce(&GameConsoleCamera<'_>) -> R,
  ) -> ConsoleReply {
    match self.game.as_ref() {
      Some(game) => act(&GameConsoleCamera {
        camera_manager: game.camera_manager,
        game_loop: game.game_loop,
      })
      .into(),
      None => ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME)),
    }
  }

  /// Runs `act` on the running game's weather, or answers that no game runs.
  pub(crate) fn with_weather(
    &mut self,
    act: impl FnOnce(&mut GameConsoleWeather<'_>) -> ConsoleAnswer,
  ) -> ConsoleAnswer {
    match self.game.as_mut() {
      Some(game) => act(&mut game.weather),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Runs `act` on the level music, or answers that no game runs.
  pub(crate) fn with_music(&self, act: impl FnOnce(&GameConsoleMusic<'_>) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game.as_ref() {
      Some(game) => act(&game.music),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Runs `act` on recent frame times, or answers that no game runs.
  pub fn with_frame_times(&self, act: impl FnOnce(&Mutex<GameFrameTimes>) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game.as_ref() {
      Some(game) => act(game.frame_times),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Runs `act` on the A-Life history, or answers that no game runs.
  pub(crate) fn with_alife_history(&self, act: impl FnOnce(&GameAlifeHistory) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game.as_ref() {
      Some(game) => act(game.alife_history),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Returns the player's raw id as the latest frame names it; `None` with no game or before its first frame.
  pub(crate) fn find_player(&self) -> Option<u64> {
    let game: &GameLoop<GameState> = self.get_loop()?;

    game
      .get_snapshots()
      .get_latest()
      .map(|frame| frame.state.player.get_raw())
  }

  /// Returns the running game's loop, `None` while it opens.
  pub fn get_loop(&self) -> Option<&GameLoop<GameState>> {
    self.game.as_ref().map(|game| game.game_loop)
  }

  /// Settings group of key bindings overriding the tree's, main and secondary.
  pub(crate) const BINDINGS: &'static str = "input.bindings";
  pub(crate) const BINDINGS_SECONDARY: &'static str = "input.bindings_secondary";

  /// Binds the action named `name` to `key`, by SDL name (X-Ray names read as SDL's), in the second key's bindings
  /// where `is_second`, else the main's, or to none to restore the tree's. Shows both of its bindings with no key.
  pub(crate) fn bind(&mut self, name: &str, key: Option<&str>, is_second: bool) -> ConsoleAnswer {
    let Some(action) = GameAction::of_name(name) else {
      let names: Vec<&str> = GameAction::ALL.into_iter().map(GameAction::get_name).collect();

      return ConsoleAnswer::fail(format!("No action is named '{name}': bind one of {}", names.join(", ")));
    };
    let path = |group: &str| format!("{group}.{}", action.get_name());
    let Some(key) = key.map(str::trim).filter(|key| !key.is_empty()) else {
      return self.show_settings(&[path(Self::BINDINGS), path(Self::BINDINGS_SECONDARY)]);
    };
    let path: String = path(if is_second {
      Self::BINDINGS_SECONDARY
    } else {
      Self::BINDINGS
    });

    if key.eq_ignore_ascii_case("none") {
      return self.set_variable(&path, key);
    }

    if GameBindings::find_key(key).is_none() {
      return ConsoleAnswer::fail(format!(
        "No key is named '{key}': name it in one word as SDL does or as X-Ray does, as W or kLSHIFT"
      ));
    }

    let sdl: String = GameKeyNames::to_sdl(key).unwrap_or_else(|| String::from(key));

    self.set_variable(&path, &sdl)
  }

  /// Shows the settings at `paths`, a line each, or refuses the first the settings do not hold.
  fn show_settings(&self, paths: &[String]) -> ConsoleAnswer {
    let entries: Vec<GameSettingEntry> = self.settings.get_entries();
    let mut lines: Vec<String> = Vec::with_capacity(paths.len());

    for path in paths {
      match entries.iter().find(|entry| entry.path == *path) {
        Some(entry) => lines.push(format!("{} = {}", entry.path, entry.value)),
        None => return ConsoleAnswer::fail(format!("The settings hold no {path}")),
      }
    }

    ConsoleAnswer::succeed(lines)
  }

  /// Saves settings changed since the last save to the settings file, answering where, or that nothing changed.
  pub(crate) fn save(&mut self) -> ConsoleAnswer {
    let count: usize = self.settings.count_unsaved();

    match self.settings.save() {
      Ok(None) => ConsoleAnswer::succeed(vec![String::from("No setting changed since the last save")]),
      Ok(Some(file)) => ConsoleAnswer::succeed(vec![Self::describe_saved(count, &file)]),
      Err(error) => ConsoleAnswer::fail(format!("The settings were not saved: {error}")),
    }
  }

  /// Describes a save of `count` settings to `file`.
  fn describe_saved(count: usize, file: &Path) -> String {
    format!(
      "Saved {count} {} to '{}'",
      if count == 1 { "setting" } else { "settings" },
      file.display()
    )
  }

  /// Describes the group of settings dotted path `name` opens (`view.shadows`) by its size and the line listing it;
  /// none where no setting is in it.
  fn describe_group(&self, name: &str) -> Option<Vec<String>> {
    let group: String = format!("{}.", name.trim_end_matches('.'));
    let count: usize = self
      .settings
      .get_entries()
      .iter()
      .filter(|entry| entry.path.starts_with(&group))
      .count();

    if count == 0 {
      return None;
    }

    let listing: GameSettingsListArguments = GameSettingsListArguments {
      part: Some(group.clone()),
    };

    Some(vec![match GameSettingsListCommand::create_line(&listing) {
      Ok(line) => format!("{group} is a group of {count} variables; `{line}` lists them"),
      Err(refusal) => {
        log::error!("The line listing the settings group {group} is refused: {refusal}");

        format!("{group} is a group of {count} variables")
      }
    }])
  }
}

impl ConsoleContext for GameConsoleState<'_> {
  /// Answers the run's level, as its command line resolved it.
  fn is_development(&self) -> bool {
    self.is_development
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    self
      .settings
      .get_entries()
      .into_iter()
      .map(|GameSettingEntry { path, value }| ConsoleVariable { name: path, value })
      .collect()
  }

  /// Sets setting `name` within renderer bounds, answering its new value.
  fn set_variable(&mut self, name: &str, value: &str) -> ConsoleAnswer {
    let entry: GameSettingEntry = match self.settings.set(name, value) {
      Ok(entry) => entry,
      Err(reason) => return ConsoleAnswer::fail(format!("{name} left as it is: {reason}")),
    };
    let mut lines: Vec<String> = vec![format!("{} = {}", entry.path, entry.value)];

    if name.starts_with(Self::WINDOW_GROUP) {
      lines.push(String::from(Self::WINDOW_NEXT_START));
    }

    ConsoleAnswer::succeed(lines)
  }

  /// Describes setting `name` (`GameSettingHelp`): kind, words or bounds, and for window settings when they apply;
  /// or the group of settings `name` opens, with the line listing it.
  fn describe_variable(&self, name: &str) -> Option<Vec<String>> {
    let Some(mut lines) = GameSettingHelp::list_lines(name) else {
      return self.describe_group(name);
    };

    if name.starts_with(Self::WINDOW_GROUP) {
      lines.push(String::from(Self::WINDOW_NEXT_START));
    }

    Some(lines)
  }

  /// Lists the game graph's levels while a game runs, and every bindable action with what it does; the tree's
  /// spawns are listed nowhere yet, so a spawn's word is play's to check.
  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    match list {
      GameTravelCommand::LEVELS => {
        (!self.levels.is_empty()).then(|| self.levels.iter().map(|level| ConsoleValue::new(level, "")).collect())
      }
      GameBindCommand::ACTIONS => Some(
        GameAction::ALL
          .into_iter()
          .map(|action| ConsoleValue::new(action.get_name(), action.get_title()))
          .collect(),
      ),
      _ => None,
    }
  }
}
