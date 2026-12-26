use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::weather::game_weather_commands::GameWeatherCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Arguments of `weather list`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameWeatherListArguments {
  /// Lists every cycle of the game instead of the level's
  #[argument(keyword)]
  pub(crate) all: bool,
}

/// `weather list [all]`: lists the cycles the level offers, marking the one it starts in, or every cycle of the game.
///
/// Development runs only.
pub(crate) struct GameWeatherListCommand;

impl CommandDeclaration for GameWeatherListCommand {
  const NAME: &'static str = "list";
  const GROUP: Option<&'static str> = Some(GameWeatherCommands::WEATHER);
  const ABOUT: &'static str = "lists the weather cycles of the level, starting with the one it begins in, or with \
    all, every cycle of the game";

  type Availability = Development;
  type Arguments = GameWeatherListArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeatherListCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameWeatherListArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_weather(|weather| weather.list(arguments.all)))
  }
}
