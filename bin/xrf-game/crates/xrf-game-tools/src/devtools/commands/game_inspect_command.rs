use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandRefusal, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_objects::ObjectId;
use xrf_game_server::{GameInspectRead, GameInspectTarget, GameServerLine};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;

/// Arguments of `inspect`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInspectArguments {
  /// The object's id, as the A-Life and inspector panels write it
  pub(crate) id: u64,
}

/// `inspect <id>`: opens the inspector panel on an object of the running game.
///
/// The object is read between two ticks. An id no object can have, or a missing game, is refused.
pub(crate) struct GameInspectCommand;

impl GameInspectCommand {
  /// Creates the line that inspects object `id`.
  ///
  /// # Errors
  ///
  /// Refuses an id outside the declared bounds, which no object has.
  pub(crate) fn create_object_line(id: ObjectId) -> Result<String, CommandRefusal> {
    Self::create_line(&GameInspectArguments { id: id.get_raw() })
  }
}

impl CommandDeclaration for GameInspectCommand {
  const NAME: &'static str = "inspect";
  const ABOUT: &'static str =
    "shows an object of the running game in the inspector panel, opening it, and says who it is";

  type Availability = Development;
  type Arguments = GameInspectArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameInspectCommand {
  fn run(line: &mut GameToolsLine<'_>, arguments: GameInspectArguments) -> ConsoleReply {
    let Some(id) = ObjectId::of_raw(arguments.id) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{}' is no object id: give its number, as the A-Life and inspector panels write it",
        arguments.id
      )));
    };

    if line.console.server.get_loop().is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME));
    }

    line.panels.inspect(id);
    line.console.server.ask(GameInspectRead {
      target: GameInspectTarget::Id(id),
    })
  }
}
