use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::weather::game_weather_command::GameWeatherCommand;
use crate::console::commands::weather::game_weather_fx_command::GameWeatherFxCommand;
use crate::console::commands::weather::game_weather_list_command::GameWeatherListCommand;
use crate::console::commands::weather::game_weather_set_command::GameWeatherSetCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for level weather, naming cycles and effects as X-Ray's scripts do.
///
/// They belong to presentation and are neither recorded nor saved.
pub(crate) struct GameWeatherCommands;

impl GameWeatherCommands {
  /// Name of the weather group; entered alone, it shows what plays.
  pub(crate) const WEATHER: &'static str = "weather";

  /// Registers the weather commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameWeatherCommand>());
    registry.register(ConsoleCommand::of::<GameWeatherListCommand>());
    registry.register(ConsoleCommand::of::<GameWeatherSetCommand>());
    registry.register(ConsoleCommand::of::<GameWeatherFxCommand>());
  }
}
