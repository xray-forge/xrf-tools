use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::logic::state_machine::game_state_machine_read::GameStateMachineRead;

/// Arguments of `logic state_machine`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicStateMachineArguments {
  /// Name of the state machine, as `logic state_machines` lists it
  pub(crate) name: String,
}

/// `logic state_machine <name>`: shows one state machine. Development runs only.
pub(crate) struct GameLogicStateMachineCommand;

impl CommandDeclaration for GameLogicStateMachineCommand {
  const NAME: &'static str = "state_machine";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "shows a state machine: the state it is in, its states and transitions, and what each \
    transition out of that state, marked >, still waits for";

  type Availability = Development;
  type Arguments = GameLogicStateMachineArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicStateMachineCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicStateMachineArguments) -> ConsoleReply {
    line.ask(GameStateMachineRead { name: arguments.name })
  }
}
