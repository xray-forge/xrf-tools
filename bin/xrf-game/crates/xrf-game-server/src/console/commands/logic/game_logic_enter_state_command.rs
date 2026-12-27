use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `logic enter_state`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicEnterStateArguments {
  /// Name of the state machine, as `logic state_machines` lists it
  pub(crate) state_machine: String,
  /// State to enter; its initial one by default
  pub(crate) state: Option<String>,
}

/// `logic enter_state <state_machine> [state]`: puts a state machine in a state. Goes through the loop, so it is
/// recorded, and refused during replays.
pub(crate) struct GameLogicEnterStateCommand;

impl CommandDeclaration for GameLogicEnterStateCommand {
  const NAME: &'static str = "enter_state";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "puts a state machine in a state on the next tick, whatever state it is in, and runs the \
    actions of entering it. Starts one that has not started. Saves keep it";

  type Availability = Development;
  type Arguments = GameLogicEnterStateArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicEnterStateCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicEnterStateArguments) -> ConsoleReply {
    let GameLogicEnterStateArguments { state_machine, state } = arguments;
    let done: String = match &state {
      Some(state) => format!("State machine '{state_machine}' enters '{state}'"),
      None => format!("State machine '{state_machine}' enters its initial state"),
    };

    line.send(
      GameCommandKind::World(GameWorldCommand::EnterState { state_machine, state }),
      &done,
    )
  }
}
