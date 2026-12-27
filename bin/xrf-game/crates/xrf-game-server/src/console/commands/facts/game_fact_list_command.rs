use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::facts::game_fact_commands::GameFactCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::facts::game_fact_list_read::GameFactListRead;

/// Arguments of `facts list`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameFactListArguments {
  /// Part of the names to list; without it, the facts this game has set
  pub(crate) text: Option<String>,
}

/// `facts list [text]`: lists the facts this game has set, or every fact whose name contains a text. Development runs
/// only.
pub(crate) struct GameFactListCommand;

impl CommandDeclaration for GameFactListCommand {
  const NAME: &'static str = "list";
  const GROUP: Option<&'static str> = Some(GameFactCommands::FACTS);
  const ABOUT: &'static str = "lists the world's facts that this game has set, or, with a text, every fact whose \
    name contains it: at most 50, by name";

  type Availability = Development;
  type Arguments = GameFactListArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameFactListCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameFactListArguments) -> ConsoleReply {
    line.ask(GameFactListRead { text: arguments.text })
  }
}
