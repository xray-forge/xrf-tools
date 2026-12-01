use std::fmt::Display;
use std::path::Path;
use std::sync::Mutex;

use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleReply, ConsoleVariable, Pending};
use xrf_game_loop::{GameLoop, LoopAnswer, LoopOutcome, LoopRefusal};
use xrf_game_settings::{GameSettingDescription, GameSettingEntry, GameSettingsStore};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::lent::game_console_camera::GameConsoleCamera;
use crate::console::lent::game_console_game::GameConsoleGame;
use crate::console::lent::game_console_music::GameConsoleMusic;
use crate::console::lent::game_console_pace::GameConsolePace;
use crate::console::lent::game_console_weather::GameConsoleWeather;
use crate::developer::game_panels::GamePanels;
use crate::input::game_action::GameAction;
use crate::input::game_bindings::GameBindings;
use crate::input::game_key_names::GameKeyNames;
use crate::input::game_window_input::GameWindowInput;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::game_read::GameRead;
use crate::render::game_frame_times::GameFrameTimes;
use crate::state::game_command::GameCommand;
use crate::state::game_refusal::GameRefusal;
use crate::state::game_state::GameState;
use crate::timing::game_main_times::GameMainTimes;
use crate::timing::game_tick_times::GameTickTimes;

/// What one line of the game's console runs against, borrowed for that line: the settings store play owns, whose
/// settings are the console's variables; the developer layer's panels the game holds open; whether the window's own
/// input plays; what the main thread's work costs; where the line's asks of play go; and what it is lent of the running
/// game (its loop, read between two ticks or sent a command, its weather, and what its view follows), none while the
/// game opens.
pub(crate) struct GameConsoleState<'a> {
  pub(crate) settings: &'a mut GameSettingsStore,
  pub(crate) panels: &'a mut GamePanels,
  pub(crate) window_input: &'a mut GameWindowInput,
  pub(crate) main_times: &'a GameMainTimes,
  pub(crate) effects: &'a mut Vec<GameConsoleEffect>,
  pub(crate) game: Option<GameConsoleGame<'a>>,
}

impl GameConsoleState<'_> {
  /// The settings group the window opens by, which it reads only as it opens.
  const WINDOW_GROUP: &'static str = "window.";

  /// What a window setting says of when it is taken.
  const WINDOW_NEXT_START: &'static str = "The window takes it the next time the game starts";

  /// What a line asking the game answers while none runs, and what a panel says of a control the console would refuse
  /// so.
  pub(crate) const NO_GAME: &'static str = "No game runs yet: the level is still opening";

  /// Asks the running game `read`, answered once the loop read it between two ticks, which wakes the main thread; at
  /// once where no game runs yet.
  pub(crate) fn ask<Q: GameRead>(&self, read: Q) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    ConsoleReply::Later(read.ask(game, Q::describe, ConsoleReply::LOST))
  }

  /// Sends `command` to the running game's loop, answering `done` once the tick that takes it took it, or
  /// `Not taken: <why>` where the state refused it; at once, why not where the loop does not take it: no game runs
  /// yet, or the loop's refusal (`GameLoop::send`: a replay lets live commands go, or it stopped). While the game is
  /// paused no tick comes to answer, so it answers `done` at once with that the tick taking it waits for the game to
  /// step again, a refusal then left to the log as the player's commands leave theirs.
  pub(crate) fn send(&self, command: GameCommand, done: &str) -> ConsoleReply {
    let Some(game) = self.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME));
    };

    if game.get_feed().is_paused() {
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
          move |answer: LoopAnswer<GameRefusal>| match answer.outcome {
            LoopOutcome::Taken => ConsoleAnswer::succeed(vec![done]),
            LoopOutcome::Refused(refusal) => ConsoleAnswer::fail(Self::describe_not_taken(refusal)),
          },
          // The loop stopped before the tick that would have taken it.
          Self::describe_not_taken(LoopRefusal::Stopped),
        ))
      }
      Err(refusal) => ConsoleReply::Now(ConsoleAnswer::fail(Self::describe_not_taken(refusal))),
    }
  }

  /// How a command the loop or the state did not take is said, for `refusal`.
  fn describe_not_taken(refusal: impl Display) -> String {
    format!("Not taken: {refusal}")
  }

  /// Runs `act` on the running game's pace, answering what it answers; where no game runs yet, that none does.
  pub(crate) fn with_pace(&self, act: impl FnOnce(&GameConsolePace<'_>) -> ConsoleReply) -> ConsoleReply {
    match self.get_loop() {
      Some(game_loop) => act(&GameConsolePace { game_loop }),
      None => ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME)),
    }
  }

  /// Runs `act` on what the running game's view follows, answering what it answers, at once or later; where no game
  /// runs yet, that none does.
  pub(crate) fn with_camera<R: Into<ConsoleReply>>(
    &self,
    act: impl FnOnce(&GameConsoleCamera<'_>) -> R,
  ) -> ConsoleReply {
    match self.game.as_ref() {
      Some(game) => act(&GameConsoleCamera {
        viewpoint: game.viewpoint,
        game_loop: game.game_loop,
      })
      .into(),
      None => ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_GAME)),
    }
  }

  /// Runs `act` on the running game's weather, answering what it answers; where no game runs yet, that none does.
  pub(crate) fn with_weather(
    &mut self,
    act: impl FnOnce(&mut GameConsoleWeather<'_>) -> ConsoleAnswer,
  ) -> ConsoleAnswer {
    match self.game.as_mut() {
      Some(game) => act(&mut game.weather),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Runs `act` on the running game's level music, answering what it answers; where no game runs yet, that none does.
  pub(crate) fn with_music(&self, act: impl FnOnce(&GameConsoleMusic<'_>) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game.as_ref() {
      Some(game) => act(&game.music),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Runs `act` on the running view's recent frame times, answering what it answers; where no game runs yet, that none
  /// does.
  pub(crate) fn with_frame_times(&self, act: impl FnOnce(&Mutex<GameFrameTimes>) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game.as_ref() {
      Some(game) => act(game.frame_times),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Runs `act` on what A-Life told the running game, answering what it answers; where no game runs yet, that none
  /// does.
  pub(crate) fn with_alife_history(&self, act: impl FnOnce(&GameAlifeHistory) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game.as_ref() {
      Some(game) => act(game.alife_history),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// Runs `act` on what the running game's loop last published of its ticks' costs, answering what it answers; where
  /// no game runs yet, that none does.
  pub(crate) fn with_tick_times(&self, act: impl FnOnce(&GameTickTimes) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.get_loop() {
      Some(game_loop) => act(&GameTickTimes::read(game_loop)),
      None => ConsoleAnswer::fail(Self::NO_GAME),
    }
  }

  /// The running game's loop, none while the game opens.
  fn get_loop(&self) -> Option<&GameLoop<GameState>> {
    self.game.as_ref().map(|game| game.game_loop)
  }

  /// The settings groups of the keys bound in place of the tree's, main and second.
  pub(crate) const BINDINGS: &'static str = "input.bindings";
  pub(crate) const BINDINGS_SECONDARY: &'static str = "input.bindings_secondary";

  /// The setting `sensitivity` sets.
  pub(crate) const SENSITIVITY: &'static str = "input.sensitivity";

  /// Binds the action `argument` names to the key it names next, in the bindings group `group`, by SDL's name (an
  /// X-Ray name read as SDL's), or to none, restoring the tree's; shows the binding where it names no key.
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

  /// Sets the setting at `path` to `value`, or shows it where there is none.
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

  /// Saves the settings changed since the last save into the settings file, answering where; nothing to save is said
  /// so.
  pub(crate) fn save(&mut self) -> ConsoleAnswer {
    let count: usize = self.settings.count_unsaved();

    match self.settings.save() {
      Ok(None) => ConsoleAnswer::succeed(vec![String::from("No setting changed since the last save")]),
      Ok(Some(file)) => ConsoleAnswer::succeed(vec![Self::describe_saved(count, &file)]),
      Err(error) => ConsoleAnswer::fail(format!("The settings were not saved: {error}")),
    }
  }

  /// How a save of `count` settings to `file` is said.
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

  /// Sets the setting at the path `name` in the store, answering it as it now reads, held to the renderer's bounds.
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

  /// What the setting at the path `name` takes as the store's settings hold it (`GameSettingDescription`): its kind,
  /// its words or the bounds a value is held to, and for the window's when it is taken.
  fn describe_variable(&self, name: &str) -> Option<Vec<String>> {
    let mut lines: Vec<String> = GameSettingDescription::of(self.settings.get(), name)?.get_lines();

    if name.starts_with(Self::WINDOW_GROUP) {
      lines.push(String::from(Self::WINDOW_NEXT_START));
    }

    Some(lines)
  }
}
