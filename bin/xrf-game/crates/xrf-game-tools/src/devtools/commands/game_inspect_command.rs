use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArgumentError, CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_objects::ObjectId;
use xrf_game_server::{GameInspectRead, GameObjectReference, GameServerLine};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;

/// Arguments of `inspect`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInspectArguments {
  /// Id of the object, as `find` and the A-Life and inspector panels show it, its placement key or its story id
  pub(crate) object: String,
}

/// `inspect <object>`: opens the inspector panel on an object of the running game.
///
/// The object is read between two ticks. An id no object can have, or a missing game, is refused.
pub(crate) struct GameInspectCommand;

impl GameInspectCommand {
  /// Creates the line that inspects object `id`.
  ///
  /// # Errors
  ///
  /// Refuses a line that does not fit the command's own signature, which no id gives.
  pub(crate) fn create_object_line(id: ObjectId) -> Result<String, CommandArgumentError> {
    Self::create_line(&GameInspectArguments { object: id.to_string() })
  }
}

impl CommandDeclaration for GameInspectCommand {
  const NAME: &'static str = "inspect";
  const ABOUT: &'static str = "opens the inspector panel on an object of the running game, and names the object";

  type Availability = Development;
  type Arguments = GameInspectArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameInspectCommand {
  fn run(line: &mut GameToolsLine<'_>, arguments: GameInspectArguments) -> ConsoleReply {
    let target: GameObjectReference = match GameObjectReference::parse(&arguments.object) {
      Ok(target) => target,
      Err(reason) => return ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    };

    if line.console.server.get_loop().is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME));
    }

    line.panels.inspect(target.clone());
    line.console.server.ask(GameInspectRead { target })
  }
}
