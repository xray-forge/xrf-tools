use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration, CommandRefusal};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_objects::ObjectId;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_target::GameInspectTarget;
use crate::tools::devtools::game_panels::GamePanels;

/// What `inspect` takes: the object to show.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameInspectArguments {
  /// The object's id, as the A-Life and inspector panels write it
  pub(crate) id: u64,
}

/// `inspect <id>`: shows an object of the running game in the inspector panel, opening it, and reads who it is between
/// two ticks; refused for an id no object can have or with no game, and not built in without the panels. The A-Life
/// and inspector panels run it as lines.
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
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GameInspectArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameInspectCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameInspectArguments) -> ConsoleReply {
    if state.extensions.get::<GamePanels>().is_none() {
      return ConsoleReply::Now(GameConsoleState::describe_not_built_in(Self::NAME));
    }

    let Some(id) = ObjectId::of_raw(arguments.id) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{}' is no object id: give its number, as the A-Life and inspector panels write it",
        arguments.id
      )));
    };

    if state.game.is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameConsoleState::NO_GAME));
    }

    if let Some(panels) = state.extensions.get_mut::<GamePanels>() {
      panels.inspect(id);
    }

    state.ask(GameInspectRead {
      target: GameInspectTarget::Id(id),
    })
  }
}
