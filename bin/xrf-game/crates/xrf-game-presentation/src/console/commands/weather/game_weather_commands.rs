use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::weather::game_weather_command::GameWeatherCommand;
use crate::console::commands::weather::game_weather_fx_command::GameWeatherFxCommand;
use crate::console::commands::weather::game_weather_list_command::GameWeatherListCommand;
use crate::console::commands::weather::game_weather_set_command::GameWeatherSetCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for level weather: what plays, what the level offers, and playing cycles or effects by X-Ray
/// script names. They belong to presentation and are neither recorded nor saved.
pub(crate) struct GameWeatherCommands;

impl GameWeatherCommands {
  /// The weather group's name: `weather` shows what plays, its verbs list and play.
  pub(crate) const WEATHER: &'static str = "weather";

  /// Registers weather commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameWeatherCommand>());
    registry.register(ConsoleCommand::of::<GameWeatherListCommand>());
    registry.register(ConsoleCommand::of::<GameWeatherSetCommand>());
    registry.register(ConsoleCommand::of::<GameWeatherFxCommand>());
  }
}
