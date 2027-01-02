use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::logic::state_machine::game_state_machine_list_read::GameStateMachineListRead;

/// Arguments of `logic state_machines`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicStateMachinesArguments {
  /// Part of the names of the state machines; every one without it
  pub(crate) text: Option<String>,
}

/// `logic state_machines [text]`: lists the world's state machines. Development runs only.
pub(crate) struct GameLogicStateMachinesCommand;

impl CommandDeclaration for GameLogicStateMachinesCommand {
  const NAME: &'static str = "state_machines";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "lists the world's state machines, quests among them, at most 50: the state each is in and for \
    how long, those running first. One that runs for a subject has a line for each";

  type Availability = Development;
  type Arguments = GameLogicStateMachinesArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicStateMachinesCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicStateMachinesArguments) -> ConsoleReply {
    line.ask(GameStateMachineListRead {
      text: arguments.text,
      rows: GameStateMachineListRead::ROWS,
      is_of_quests: false,
    })
  }
}
