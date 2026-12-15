use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::weather::game_weather_commands::GameWeatherCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `weather list` takes: whether to list every cycle the game has, or the level's alone.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameWeatherListArguments {
  /// List every cycle the game has in place of the level's
  #[argument(keyword)]
  pub(crate) all: bool,
}

/// `weather list [all]`, a verb of the weather group: lists the cycles the level offers, the one it starts in marked,
/// or every cycle the game has. A read, so a development build's.
pub(crate) struct GameWeatherListCommand;

impl CommandDeclaration for GameWeatherListCommand {
  const NAME: &'static str = "list";
  const GROUP: Option<&'static str> = Some(GameWeatherCommands::WEATHER);
  const ABOUT: &'static str = "the cycles the level offers, the first it starts in; all lists every cycle the game has";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GameWeatherListArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeatherListCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameWeatherListArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_weather(|weather| weather.list(arguments.all)))
  }
}
