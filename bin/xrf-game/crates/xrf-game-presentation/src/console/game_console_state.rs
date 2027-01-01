use std::path::Path;
use std::sync::{Arc, Mutex};

use xrf_collections::BTreeMap;
use xrf_game_command::CommandDeclaration;
use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleReply, ConsoleValue, ConsoleVariable};
use xrf_game_server::{GameFlowStage, GameServerLine};
use xrf_game_settings::{GameBindingPath, GameInputSettings, GameSettingEntry, GameSettingHelp, GameSettingsStore};

use crate::console::commands::settings::game_bind_command::GameBindCommand;
use crate::console::commands::settings::game_settings_list_command::{
  GameSettingsListArguments, GameSettingsListCommand,
};
use crate::console::context::game_console_camera::GameConsoleCamera;
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::input::game_bindings::GameBindings;
use crate::input::game_input_actions::GameInputActions;
use crate::input::game_key_names::GameKeyNames;
use crate::input::game_window_input::GameWindowInput;
use crate::play::timing::game_main_times::GameMainTimes;
use crate::render::game_frame_times::GameFrameTimes;
use crate::screenshot::game_screenshot_request::GameScreenshotRequest;

/// State one console line runs against: the server's line, play's state and the running game, absent until it opens.
///
/// The settings store holds the console's variables.
pub struct GameConsoleState<'a> {
  /// Line the server's commands run in.
  pub server: GameServerLine<'a>,
  pub(crate) settings: &'a mut GameSettingsStore,
  /// Actions that keys may be bound to.
  pub(crate) actions: GameInputActions,
  pub(crate) window_input: &'a mut GameWindowInput,
  pub(crate) hud_visibility: Arc<GameHudVisibility>,
  pub(crate) main_times: &'a GameMainTimes,
  pub(crate) flow: GameFlowStage,
  /// Screenshots the line requests, taken by play after it ran.
  pub(crate) screenshots: &'a mut Vec<GameScreenshotRequest>,
  pub(crate) game: Option<GameConsoleGame<'a>>,
}

impl GameConsoleState<'_> {
  /// Prefix of the settings read only when the window opens.
  const WINDOW_GROUP: &'static str = "window.";

  /// Note that a window setting applies from the next start.
  const WINDOW_NEXT_START: &'static str = "The window takes it the next time the game starts";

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
    if let Some(refusal) = self.refuse_unknown_action(name) {
      return refusal;
    }

    let path = |is_secondary: bool| GameBindingPath {
      action: String::from(name),
      is_secondary,
    };
    let Some(key) = key.map(str::trim).filter(|key| !key.is_empty()) else {
      return ConsoleAnswer::succeed(
        [path(false), path(true)]
          .into_iter()
          .map(|path| {
            let GameSettingEntry { path, value } = self.settings.get().get_binding(&path);

            format!("{path} = {value}")
          })
          .collect(),
      );
    };
    let path: String = path(is_second).format();

    if key.eq_ignore_ascii_case("none") {
      return self.set_variable(&path, key);
    }

    if GameBindings::find_key(key).is_none() {
      return ConsoleAnswer::fail(format!(
        "No key is named '{key}': name it in one word as SDL does or as X-Ray does, as W or kLSHIFT"
      ));
    }

    let sdl: String = GameKeyNames::find_sdl_name(key).unwrap_or_else(|| String::from(key));

    self.set_variable(&path, &sdl)
  }

  /// Returns whether an action `name` can be bound: the game has it, or the settings hold a key for it, which may then
  /// be changed or taken away.
  fn is_action(&self, name: &str) -> bool {
    let input: &GameInputSettings = &self.settings.get().input;

    self.actions.find(name).is_some()
      || input.bindings.get(name).is_some()
      || input.bindings_secondary.get(name).is_some()
  }

  /// Refuses the action `name` when none of that name can be bound.
  fn refuse_unknown_action(&self, name: &str) -> Option<ConsoleAnswer> {
    if self.is_action(name) {
      return None;
    }

    let names: Vec<&str> = self.actions.list().into_iter().map(|(name, _)| name).collect();

    Some(ConsoleAnswer::fail(format!(
      "No action is named '{name}': bind one of {}",
      names.join(", ")
    )))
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
      .list_variables()
      .iter()
      .filter(|variable| variable.name.starts_with(&group))
      .count();

    if count == 0 {
      return None;
    }

    let listing: GameSettingsListArguments = GameSettingsListArguments {
      part: Some(group.clone()),
    };

    Some(vec![match GameSettingsListCommand::create_line(&listing) {
      Ok(line) => format!("{group} is a group of {count} variables; `{line}` lists them"),
      Err(error) => {
        log::error!("The line listing the settings group {group} is refused: {error}");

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

  /// Lists every setting, and both keys of each action, `none` where the tree's applies.
  fn list_variables(&self) -> Vec<ConsoleVariable> {
    let bindings = self.actions.list().into_iter().flat_map(|(name, _)| {
      [false, true].map(|is_secondary| {
        self.settings.get().get_binding(&GameBindingPath {
          action: String::from(name),
          is_secondary,
        })
      })
    });
    let variables: BTreeMap<String, String> = self
      .settings
      .get_entries()
      .into_iter()
      .chain(bindings)
      .map(|GameSettingEntry { path, value }| (path, value))
      .collect();

    variables
      .into_iter()
      .map(|(name, value)| ConsoleVariable { name, value })
      .collect()
  }

  /// Sets setting `name` within its bounds and answers its new value.
  fn set_variable(&mut self, name: &str, value: &str) -> ConsoleAnswer {
    if let Some(refusal) = GameBindingPath::parse(name).and_then(|path| self.refuse_unknown_action(&path.action)) {
      return refusal;
    }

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
    if GameBindingPath::parse(name).is_some_and(|path| !self.is_action(&path.action)) {
      return None;
    }

    let Some(mut lines) = GameSettingHelp::list_lines(name) else {
      return self.describe_group(name);
    };

    if name.starts_with(Self::WINDOW_GROUP) {
      lines.push(String::from(Self::WINDOW_NEXT_START));
    }

    Some(lines)
  }

  /// Lists the bindable actions with their titles and those that only the settings bind, or a list of the server's
  /// line, such as the game graph's levels.
  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    match list {
      GameBindCommand::ACTIONS => Some(
        self
          .actions
          .list()
          .into_iter()
          .map(|(name, action)| ConsoleValue::new(name, action.get_title()))
          .chain(
            self
              .actions
              .list_unknown(&self.settings.get().input)
              .into_iter()
              .map(|name| ConsoleValue::new(name, "is bound, and no action of this game")),
          )
          .collect(),
      ),
      _ => self.server.list_supplied(list),
    }
  }
}
