use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_world::WorldWeatherTransition;

use crate::console::commands::weather::game_weather_commands::GameWeatherCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Arguments of `weather set`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameWeatherSetArguments {
  /// The weather cycle to play, by its X-Ray name; `weather list` names them
  pub cycle: String,
  /// Cut to the cycle at once in place of fading over to it
  #[argument(keyword)]
  pub cut: bool,
}

/// `weather set <cycle> [cut]`, X-Ray's `level.set_weather`: plays any cycle of the game, fading to it unless cut.
///
/// The weather panel runs it.
pub struct GameWeatherSetCommand;

impl CommandDeclaration for GameWeatherSetCommand {
  const NAME: &'static str = "set";
  const GROUP: Option<&'static str> = Some(GameWeatherCommands::WEATHER);
  const ABOUT: &'static str = "plays a weather cycle, fading over unless cut, as X-Ray's level.set_weather";

  type Availability = Development;
  type Arguments = GameWeatherSetArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeatherSetCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameWeatherSetArguments) -> ConsoleReply {
    let transition: WorldWeatherTransition = if arguments.cut {
      WorldWeatherTransition::Cut
    } else {
      WorldWeatherTransition::Fade
    };

    ConsoleReply::Now(state.with_weather(|weather| weather.set(&arguments.cycle, transition)))
  }
}
