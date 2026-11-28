use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// The console's commands for the weather the level plays, presentation's and neither recorded nor saved: what plays,
/// what the level offers, and setting a cycle or an effect by X-Ray's script names for it.
pub(crate) struct GameWeatherCommands;

impl GameWeatherCommands {
  /// Puts the weather's commands into `registry`.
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
      "set_weather",
      "<cycle> [cut]",
      "plays a weather cycle, fading over unless cut, as X-Ray's level.set_weather",
      |state: &mut GameConsoleState<'_>, argument| state.with_weather(|weather| weather.set(argument)),
    ));
    registry.register(ConsoleCommand::new(
      "set_weather_fx",
      "[effect]",
      "plays a weather effect, or stops the one playing, as X-Ray's level.set_weather_fx",
      |state: &mut GameConsoleState<'_>, argument| state.with_weather(|weather| weather.set_effect(argument)),
    ));
  }
}
