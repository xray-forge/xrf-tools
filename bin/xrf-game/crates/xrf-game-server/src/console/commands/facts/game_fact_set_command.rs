use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::commands::facts::game_fact_commands::GameFactCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `facts set`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameFactSetArguments {
  /// Name of the fact, as `facts list` shows it
  pub(crate) fact: String,
  /// New value: true or false, a whole number, a definition's name, an object's id or none; true by default
  pub(crate) value: Option<String>,
}

/// `facts set <fact> [value]`, X-Ray's `give_info_portion` and `disable_info_portion`: sets a fact of the world. Goes
/// through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameFactSetCommand;

impl CommandDeclaration for GameFactSetCommand {
  const NAME: &'static str = "set";
  const GROUP: Option<&'static str> = Some(GameFactCommands::FACTS);
  const ABOUT: &'static str = "sets a fact of the world, as X-Ray's give_info_portion does an info portion. Without a \
    value a boolean becomes true. Saves keep it";

  type Availability = Development;
  type Arguments = GameFactSetArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameFactSetCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameFactSetArguments) -> ConsoleReply {
    let GameFactSetArguments { fact, value } = arguments;
    let done: String = format!("Fact '{fact}' is {}", value.as_deref().unwrap_or("true"));

    line.send(GameCommandKind::World(GameWorldCommand::SetFact { fact, value }), &done)
  }
}
