use std::fmt::Display;
use std::path::Path;
use std::sync::Mutex;

use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleReply, ConsoleValue, ConsoleVariable, Pending};
use xrf_game_loop::{GameLoop, LoopAnswer, LoopError, LoopOutcome};
use xrf_game_settings::{GameSettingDescription, GameSettingEntry, GameSettingsStore};

use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::context::game_console_camera::GameConsoleCamera;
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_pace::GameConsolePace;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::developer::game_panels::GamePanels;
use crate::input::game_action::GameAction;
use crate::input::game_bindings::GameBindings;
use crate::input::game_key_names::GameKeyNames;
use crate::input::game_window_input::GameWindowInput;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::game_read::GameRead;
use crate::render::game_frame_times::GameFrameTimes;
use crate::run::game_flow_stage::GameFlowStage;
use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;
use crate::timing::game_main_times::GameMainTimes;
use crate::timing::game_tick_times::GameTickTimes;

/// State one console line runs against: the settings store (the console's variables), open panels, window input, main
/// thread times, the flow stage, the levels a game can move to, the effects queue and the lent running game (loop,
/// weather, view), absent while it opens.
pub(crate) struct GameConsoleState<'a> {
  pub(crate) settings: &'a mut GameSettingsStore,
  pub(crate) panels: &'a mut GamePanels,
  pub(crate) window_input: &'a mut GameWindowInput,
  pub(crate) main_times: &'a GameMainTimes,
  pub(crate) flow: GameFlowStage,
  /// Game graph level names of the game running; empty with none.
  pub(crate) levels: Vec<String>,
  pub(crate) effects: &'a mut Vec<GameConsoleEffect>,
  pub(crate) game: Option<GameConsoleGame<'a>>,
}

impl GameConsoleState<'_> {
  /// Settings group read only when the window opens.
  const WINDOW_GROUP: &'static str = "window.";

  /// Note on when a window setting takes effect.
  const WINDOW_NEXT_START: &'static str = "The window takes it the next time the game starts";

  /// Answer to game reads while no game runs, also shown by panels for such controls.
  pub(crate) const NO_GAME: &'static str = "No game runs: wait for the one opening, or start one with 'start <spawn>'";

  /// Asks the running game `read`, answered once the loop reads it between ticks and wakes the main thread; at once
  /// when no game runs.
  pub(crate) fn ask<Q: GameRead>(&self, read: Q) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    ConsoleReply::Later(read.ask(game, Q::describe, ConsoleReply::LOST))
  }

  /// Sends `command` to the loop, answering `done` once its tick takes it or `Not taken: <why>` when the state refuses.
  /// Refused at once with no game or when the loop refuses (`GameLoop::send`: replay or stopped). While paused it
  /// answers `done` at once with a note, leaving a later refusal to the log.
  pub(crate) fn send(&self, command: GameCommand, done: &str) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    if game.get_snapshots().is_paused() {
      return ConsoleReply::Now(match game.send(command) {
        Ok(()) => ConsoleAnswer::succeed(vec![String::from(done), String::from(GameConsolePace::TAKEN_LATER)]),
        Err(refusal) => ConsoleAnswer::fail(Self::describe_not_taken(refusal)),
      });
    }

    match game.send_answered(command) {
      Ok(answer) => {
        let done: String = String::from(done);

        ConsoleReply::Later(Pending::new(
          answer,
          move |answer: LoopAnswer<GameError>| match answer.outcome {
            LoopOutcome::Taken => ConsoleAnswer::succeed(vec![done]),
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
  pub(crate) fn with_frame_times(&self, act: impl FnOnce(&Mutex<GameFrameTimes>) -> ConsoleAnswer) -> ConsoleAnswer {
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

  /// Runs `act` on the loop's last published tick costs, or answers that no game runs.
  pub(crate) fn with_tick_times(&self, act: impl FnOnce(&GameTickTimes) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.get_loop() {
      Some(game_loop) => act(&GameTickTimes::read(game_loop)),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Runs `act` on the latest frame the loop published, or answers that no game runs or none is published yet.
  pub(crate) fn with_latest(&self, act: impl FnOnce(&GameFrame) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.get_loop().map(|game| game.get_snapshots().get_latest()) {
      Some(Some(frame)) => act(&frame.state),
      Some(None) => ConsoleAnswer::fail("The game has published no frame yet"),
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
  fn get_loop(&self) -> Option<&GameLoop<GameState>> {
    self.game.as_ref().map(|game| game.game_loop)
  }

  /// Settings group of key bindings overriding the tree's, main and secondary.
  pub(crate) const BINDINGS: &'static str = "input.bindings";
  pub(crate) const BINDINGS_SECONDARY: &'static str = "input.bindings_secondary";

  /// Setting `sensitivity` sets.
  pub(crate) const SENSITIVITY: &'static str = "input.sensitivity";

  /// Binds the action in `argument` to the next key, by SDL name (X-Ray names read as SDL's), in bindings `group`, or
  /// to none to restore the tree's. Shows the binding when no key is named.
  pub(crate) fn bind(&mut self, group: &str, argument: Option<&str>) -> ConsoleAnswer {
    let line: &str = argument.unwrap_or_default().trim();
    let (name, key) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let Some(action) = GameAction::of_name(name) else {
      let names: Vec<&str> = GameAction::ALL.into_iter().map(GameAction::get_name).collect();

      return ConsoleAnswer::fail(format!("No action is named '{name}': bind one of {}", names.join(", ")));
    };
    let path: String = format!("{group}.{}", action.get_name());
    let key: &str = key.trim();

    if key.is_empty() || key.eq_ignore_ascii_case("none") {
      return self.set_or_show(&path, (!key.is_empty()).then_some(key));
    }

    if GameBindings::find_key(key).is_none() {
      return ConsoleAnswer::fail(format!(
        "No key is named '{key}': name it as SDL does, as W or Left Shift"
      ));
    }

    let sdl: String = GameKeyNames::to_sdl(key).unwrap_or_else(|| String::from(key));

    self.set_or_show(&path, Some(&sdl))
  }

  /// Sets the setting at `path` to `value`, or shows it when `None`.
  pub(crate) fn set_or_show(&mut self, path: &str, value: Option<&str>) -> ConsoleAnswer {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
      Some(value) => self.set_variable(path, value),
      None => {
        let shown: Option<String> = self
          .settings
          .get_entries()
          .into_iter()
          .find(|entry| entry.path == path)
          .map(|entry| format!("{} = {}", entry.path, entry.value));

        shown.map_or_else(
          || ConsoleAnswer::fail(format!("The settings hold no {path}")),
          |line| ConsoleAnswer::succeed(vec![line]),
        )
      }
    }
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
}

impl ConsoleContext for GameConsoleState<'_> {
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

  /// Describes setting `name` (`GameSettingDescription`): kind, words or bounds, and for window settings when they
  /// apply.
  fn describe_variable(&self, name: &str) -> Option<Vec<String>> {
    let mut lines: Vec<String> = GameSettingDescription::of(self.settings.get(), name)?.get_lines();

    if name.starts_with(Self::WINDOW_GROUP) {
      lines.push(String::from(Self::WINDOW_NEXT_START));
    }

    Some(lines)
  }

  /// Offers `jump_to_level` the levels of the game running.
  fn list_argument_values(&self, command: &str, place: usize) -> Vec<ConsoleValue> {
    if command != GamePlayCommands::JUMP_TO_LEVEL || place != 0 {
      return Vec::new();
    }

    self.levels.iter().map(|level| ConsoleValue::new(level, "")).collect()
  }
}
