use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Console commands for level weather: what plays, what the level offers, and setting cycles or effects by X-Ray script
/// names. They belong to presentation and are neither recorded nor saved.
pub(crate) struct GameWeatherCommands;

impl GameWeatherCommands {
  /// Command playing a cycle.
  pub(crate) const SET_WEATHER: &'static str = "set_weather";

  /// Command playing or stopping an effect.
  pub(crate) const SET_WEATHER_FX: &'static str = "set_weather_fx";

  /// Creates the line that plays cycle `name`, cutting when `is_cut`, else fading.
  pub(crate) fn create_weather_line(name: &str, is_cut: bool) -> String {
    if is_cut {
      format!("{} {name} {}", Self::SET_WEATHER, GameConsoleWeather::CUT)
    } else {
      format!("{} {name}", Self::SET_WEATHER)
    }
  }

  /// Creates the line that plays effect `name`, or stops the current one for `None`.
  pub(crate) fn create_effect_line(name: Option<&str>) -> String {
    match name {
      Some(name) => format!("{} {name}", Self::SET_WEATHER_FX),
      None => String::from(Self::SET_WEATHER_FX),
    }
  }

  /// Registers weather commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "weather",
      "",
      "what weather plays: its cycle, the time it stands at, its keyframes, its effect",
      |state: &mut GameConsoleState<'_>, _| state.with_weather(|weather| weather.show()),
    ));
    registry.register(ConsoleCommand::new(
      "weather_list",
      "[all]",
      "the cycles the level offers, the first it starts in; all lists every cycle the game has",
      |state: &mut GameConsoleState<'_>, argument| state.with_weather(|weather| weather.list(argument)),
    ));
    registry.register(ConsoleCommand::new(
      Self::SET_WEATHER,
      "<cycle> [cut]",
      "plays a weather cycle, fading over unless cut, as X-Ray's level.set_weather",
      |state: &mut GameConsoleState<'_>, argument| state.with_weather(|weather| weather.set(argument)),
    ));
    registry.register(ConsoleCommand::new(
      Self::SET_WEATHER_FX,
      "[effect]",
      "plays a weather effect, or stops the one playing, as X-Ray's level.set_weather_fx",
      |state: &mut GameConsoleState<'_>, argument| state.with_weather(|weather| weather.set_effect(argument)),
    ));
  }
}
