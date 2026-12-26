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
  /// Weather cycle to play, by its X-Ray name; `weather list` shows the names
  pub cycle: String,
  /// Changes to the cycle at once instead of fading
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
  const ABOUT: &'static str = "plays a weather cycle, as X-Ray's level.set_weather. It fades in, or changes at once \
    with cut";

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
