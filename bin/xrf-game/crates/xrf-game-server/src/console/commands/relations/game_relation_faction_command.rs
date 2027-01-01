use xrf_game_command::{CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::relations::game_relation_arguments::GameRelationArguments;
use crate::console::commands::relations::game_relation_commands::GameRelationCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::relations::game_definition_relation_read::GameDefinitionRelationRead;
use crate::read::relations::game_relation_table::GameRelationTable;

/// `relations faction <name> [other]`: shows how factions regard each other by the definitions. Development runs only.
pub(crate) struct GameRelationFactionCommand;

impl CommandDeclaration for GameRelationFactionCommand {
  const NAME: &'static str = "faction";
  const GROUP: Option<&'static str> = Some(GameRelationCommands::RELATIONS);
  const ABOUT: &'static str = "shows how a faction regards every other and each regards it, by the definitions, or, \
    with another faction, those two alone with the line that decides each way";

  type Availability = Development;
  type Arguments = GameRelationArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameRelationFactionCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameRelationArguments) -> ConsoleReply {
    let GameRelationArguments { name, other } = arguments;

    line.ask(GameDefinitionRelationRead {
      table: GameRelationTable::Factions,
      name,
      other,
    })
  }
}
