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
  /// Name of the state machine, as `logic state_machines` lists it. A quest started with parameters has a number in
  /// its name, as `bring_item#12`
  pub(crate) name: String,
  /// Id of the object it runs for, which `logic state_machines` lists; its graph alone without it
  pub(crate) subject: Option<u64>,
}

/// `logic state_machine <name> [subject]`: shows one state machine. Development runs only.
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
    let GameLogicStateMachineArguments { name, subject } = arguments;

    line.ask(GameStateMachineRead { name, subject })
  }
}
