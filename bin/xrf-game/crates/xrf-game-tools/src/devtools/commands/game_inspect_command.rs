use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandRefusal, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_objects::ObjectId;
use xrf_game_server::{GameInspectRead, GameInspectTarget, GameServerLine};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;

/// What `inspect` takes: the object to show.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInspectArguments {
  /// The object's id, as the A-Life and inspector panels write it
  pub(crate) id: u64,
}

/// `inspect <id>`: shows an object of the running game in the inspector panel, opening it, and reads who it is between
/// two ticks; refused for an id no object can have or with no game. The A-Life and inspector panels run it as lines.
pub(crate) struct GameInspectCommand;

impl GameInspectCommand {
  /// The line inspecting object `id`.
  ///
  /// # Errors
  ///
  /// Refuses what its declaration refuses, which no object's id is.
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
