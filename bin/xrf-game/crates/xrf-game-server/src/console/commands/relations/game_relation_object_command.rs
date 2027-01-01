use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::commands::relations::game_relation_commands::GameRelationCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::relations::game_object_relation_read::GameObjectRelationRead;

/// Arguments of `relations object`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameRelationObjectArguments {
  /// Id of the creature or squad, as `find` shows it, its placement key or its story id
  pub(crate) object: String,
  /// The other one, named the same way; the player by default
  pub(crate) other: Option<String>,
}

/// `relations object <object> [other]`: shows how two creatures or squads of the running game regard each other.
/// Development runs only.
pub(crate) struct GameRelationObjectCommand;

impl CommandDeclaration for GameRelationObjectCommand {
  const NAME: &'static str = "object";
  const GROUP: Option<&'static str> = Some(GameRelationCommands::RELATIONS);
  const ABOUT: &'static str = "shows the faction and species of a creature or squad and how it and the player, or \
    another one, regard each other, with the line that decides each way";

  type Availability = Development;
  type Arguments = GameRelationObjectArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameRelationObjectCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameRelationObjectArguments) -> ConsoleReply {
    match GameObjectRelationRead::parse(&arguments.object, arguments.other.as_deref()) {
      Ok(read) => line.ask(read),
      Err(reason) => ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    }
  }
}
