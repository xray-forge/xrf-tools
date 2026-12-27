use std::path::Path;
use std::sync::Mutex;

use xrf_game_command::CommandDeclaration;
use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleReply, ConsoleValue, ConsoleVariable};
use xrf_game_server::{GameFlowStage, GameServerLine};
use xrf_game_settings::{GameSettingEntry, GameSettingHelp, GameSettingsStore};

use crate::console::commands::settings::game_bind_command::GameBindCommand;
use crate::console::commands::settings::game_settings_list_command::{
  GameSettingsListArguments, GameSettingsListCommand,
};
use crate::console::context::game_console_camera::GameConsoleCamera;
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::input::game_action::GameAction;
use crate::input::game_bindings::GameBindings;
use crate::input::game_key_names::GameKeyNames;
use crate::input::game_window_input::GameWindowInput;
use crate::play::timing::game_main_times::GameMainTimes;
use crate::render::game_frame_times::GameFrameTimes;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;

/// State one console line runs against: the server's line, play's state and the running game, absent until it opens.
///
/// The settings store holds the console's variables.
pub struct GameConsoleState<'a> {
  /// Line the server's commands run in.
  pub server: GameServerLine<'a>,
  pub(crate) settings: &'a mut GameSettingsStore,
  pub(crate) window_input: &'a mut GameWindowInput,
  pub(crate) hud_visibility: &'a GameHudVisibility,
  pub(crate) main_times: &'a GameMainTimes,
  pub(crate) flow: GameFlowStage,
  /// Screenshots the line requests, taken by play after it ran.
  pub(crate) screenshots: &'a mut Vec<GameScreenshotAsk>,
  pub(crate) game: Option<GameConsoleGame<'a>>,
}

impl GameConsoleState<'_> {
  /// Prefix of the settings read only when the window opens.
  const WINDOW_GROUP: &'static str = "window.";

  /// Note that a window setting applies from the next start.
  const WINDOW_NEXT_START: &'static str = "The window takes it the next time the game starts";

  /// Settings groups of key bindings that override the tree's, main and secondary.
  pub(crate) const BINDINGS: &'static str = "input.bindings";
  pub(crate) const BINDINGS_SECONDARY: &'static str = "input.bindings_secondary";

  /// Returns the main thread's times as play last recorded them.
  pub fn get_main_times(&self) -> &GameMainTimes {
    self.main_times
  }

  /// Runs `act` on the view target, or answers that no game runs.
  pub(crate) fn with_camera<R: Into<ConsoleReply>>(
    &self,
    act: impl FnOnce(&GameConsoleCamera<'_>) -> R,
  ) -> ConsoleReply {
    match self.game.as_ref() {
      Some(game) => act(&GameConsoleCamera {
        camera_manager: game.camera_manager,
        game_loop: game.server.game_loop,
      })
      .into(),
      None => ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME)),
    }
  }

  /// Runs `act` on the running game's weather, or answers that no game runs.
  pub(crate) fn with_weather(
    &mut self,
    act: impl FnOnce(&mut GameConsoleWeather<'_>) -> ConsoleAnswer,
  ) -> ConsoleAnswer {
    match self.game.as_mut() {
      Some(game) => act(&mut game.weather),
      None => ConsoleAnswer::fail(GameServerLine::NO_GAME),
    }
  }

  /// Runs `act` on the level music, or answers that no game runs.
  pub(crate) fn with_music(&self, act: impl FnOnce(&GameConsoleMusic<'_>) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game.as_ref() {
      Some(game) => act(&game.music),
      None => ConsoleAnswer::fail(GameServerLine::NO_GAME),
    }
  }

  /// Runs `act` on recent frame times, or answers that no game runs.
  pub fn with_frame_times(&self, act: impl FnOnce(&Mutex<GameFrameTimes>) -> ConsoleAnswer) -> ConsoleAnswer {
    match self.game.as_ref() {
      Some(game) => act(game.frame_times),
      None => ConsoleAnswer::fail(GameServerLine::NO_GAME),
    }
  }

  /// Binds the action `name` to `key`, an SDL or X-Ray name, in the secondary bindings when `is_second`.
  ///
  /// `none` restores the tree's key, and no key shows both bindings.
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

  /// Lists the settings at `paths`, one per line, or refuses the first unknown path.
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

  /// Saves the settings changed since the last save, answering with the file or that nothing changed.
  pub(crate) fn save(&mut self) -> ConsoleAnswer {
    let count: usize = self.settings.count_unsaved();

    match self.settings.save() {
      Ok(None) => ConsoleAnswer::succeed(vec![String::from("No setting changed since the last save")]),
      Ok(Some(file)) => ConsoleAnswer::succeed(vec![Self::describe_saved(count, &file)]),
      Err(error) => ConsoleAnswer::fail(format!("The settings were not saved: {error}")),
    }
  }

  /// Describes the save of `count` settings to `file`.
  fn describe_saved(count: usize, file: &Path) -> String {
    format!(
      "Saved {count} {} to '{}'",
      if count == 1 { "setting" } else { "settings" },
      file.display()
    )
  }

  /// Describes the settings group `name` (`view.shadows`) by its size and the line that lists it, or `None` for an
  /// empty group.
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
  /// Returns whether this is a development run, as the server's line holds it.
  fn is_development(&self) -> bool {
    self.server.is_development()
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    self
      .settings
      .get_entries()
      .into_iter()
      .map(|GameSettingEntry { path, value }| ConsoleVariable { name: path, value })
      .collect()
  }

  /// Sets setting `name` within its bounds and answers its new value.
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

  /// Describes setting `name` by its explanation, kind and values or bounds (`GameSettingHelp`), or the settings group
  /// `name`.
  ///
  /// A window setting also says when it applies.
  fn describe_variable(&self, name: &str) -> Option<Vec<String>> {
    let Some(mut lines) = GameSettingHelp::list_lines(name) else {
      return self.describe_group(name);
    };

    if name.starts_with(Self::WINDOW_GROUP) {
      lines.push(String::from(Self::WINDOW_NEXT_START));
    }

    Some(lines)
  }

  /// Lists the bindable actions with their titles, or a list of the server's line, such as the game graph's levels.
  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    match list {
      GameBindCommand::ACTIONS => Some(
        GameAction::ALL
          .into_iter()
          .map(|action| ConsoleValue::new(action.get_name(), action.get_title()))
          .collect(),
      ),
      _ => self.server.list_supplied(list),
    }
  }
}
