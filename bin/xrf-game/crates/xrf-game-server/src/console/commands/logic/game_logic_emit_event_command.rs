use serde::{Deserialize, Serialize};
use xrf_collections::BTreeMap;
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameEmitEventCommand, GameWorldCommand};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `logic emit_event`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicEmitEventArguments {
  /// Event, as `when.event` names it and `logic events` lists it
  pub(crate) event: String,
  /// Entities it concerns, each as `role=id` with an id that `find` shows: `subject=7 killer=3`; one left out is nobody
  #[serde(default)]
  pub(crate) roles: Vec<String>,
}

impl GameLogicEmitEventArguments {
  /// Reads the entities by their roles.
  ///
  /// # Errors
  ///
  /// Returns the reason one does not read.
  fn read_roles(&self) -> Result<BTreeMap<String, u64>, String> {
    let mut roles: BTreeMap<String, u64> = BTreeMap::new();

    for text in &self.roles {
      let Some((role, Ok(object))) = text.split_once('=').map(|(role, id)| (role, id.parse::<u64>())) else {
        return Err(format!("'{text}' is no entity of a role: write subject=7"));
      };

      if roles.insert(String::from(role), object).is_some() {
        return Err(format!("The role '{role}' is given twice"));
      }
    }

    Ok(roles)
  }
}

/// `logic emit_event <event> [role=id]..`: emits an event for the world's logic. Goes through the loop, so it is
/// recorded, and refused during replays.
pub(crate) struct GameLogicEmitEventCommand;

impl CommandDeclaration for GameLogicEmitEventCommand {
  const NAME: &'static str = "emit_event";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "wakes the rules and state machines that wait for an event as if it had happened. Nothing \
    else changes: nobody dies of a death emitted, and no script hears it";

  type Availability = Development;
  type Arguments = GameLogicEmitEventArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicEmitEventCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicEmitEventArguments) -> ConsoleReply {
    let roles: BTreeMap<String, u64> = match arguments.read_roles() {
      Ok(roles) => roles,
      Err(message) => return ConsoleReply::Now(ConsoleAnswer::fail(message)),
    };
    let done: String = format!("Event '{}' is emitted", arguments.event);

    line.send(
      GameCommandKind::World(GameWorldCommand::EmitEvent(GameEmitEventCommand {
        event: arguments.event,
        roles,
      })),
      &done,
    )
  }
}
