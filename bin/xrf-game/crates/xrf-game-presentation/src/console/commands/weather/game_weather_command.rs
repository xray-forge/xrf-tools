use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::weather::game_weather_commands::GameWeatherCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `weather`, the weather group's own command: shows the cycle playing, the time it stands at, its keyframes and its
/// effect. A read, so a development run's.
pub(crate) struct GameWeatherCommand;

impl CommandDeclaration for GameWeatherCommand {
  const NAME: &'static str = GameWeatherCommands::WEATHER;
  const ABOUT: &'static str = "what weather plays: its cycle, the time it stands at, its keyframes, its effect";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeatherCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_weather(|weather| weather.show()))
  }
}
