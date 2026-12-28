use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameEnterStateCommand, GameWorldCommand};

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
  /// Id of the object it runs for, which `find` shows; only for a state machine that runs for a subject
  pub(crate) subject: Option<u64>,
}

/// `logic enter_state <state_machine> [state] [subject]`: puts a state machine in a state. Goes through the loop, so it
/// is recorded, and refused during replays.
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
    let GameLogicEnterStateArguments {
      state_machine,
      state,
      subject,
    } = arguments;
    let of: String = subject.map(|subject| format!(" of {subject}")).unwrap_or_default();
    let done: String = match &state {
      Some(state) => format!("State machine '{state_machine}'{of} enters '{state}'"),
      None => format!("State machine '{state_machine}' enters its initial state"),
    };

    line.send(
      GameCommandKind::World(GameWorldCommand::EnterState(GameEnterStateCommand {
        state_machine,
        subject,
        state,
      })),
      &done,
    )
  }
}
