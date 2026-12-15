use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::weather::game_weather_commands::GameWeatherCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `weather fx` takes: the effect to play, the one playing stopped with none.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameWeatherFxArguments {
  /// The weather effect to play, by its X-Ray name; the one playing stopped with none
  pub(crate) effect: Option<String>,
}

/// `weather fx [effect]`, a verb of the weather group and X-Ray's `level.set_weather_fx`: plays a weather effect, or
/// stops the one playing. The weather panel runs it.
pub(crate) struct GameWeatherFxCommand;

impl CommandDeclaration for GameWeatherFxCommand {
  const NAME: &'static str = "fx";
  const GROUP: Option<&'static str> = Some(GameWeatherCommands::WEATHER);
  const ABOUT: &'static str = "plays a weather effect, or stops the one playing, as X-Ray's level.set_weather_fx";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameWeatherFxArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeatherFxCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameWeatherFxArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_weather(|weather| weather.set_effect(arguments.effect.as_deref())))
  }
}
