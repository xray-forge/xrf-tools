use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::logic::state_machine::game_state_machine_list_read::GameStateMachineListRead;

/// Arguments of `logic quests`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicQuestsArguments {
  /// Part of the names of the quests; every one without it
  pub(crate) text: Option<String>,
}

/// `logic quests [text]`: lists the quests. Development runs only.
pub(crate) struct GameLogicQuestsCommand;

impl CommandDeclaration for GameLogicQuestsCommand {
  const NAME: &'static str = "quests";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "lists the quests, at most 50: the state each is in and for how long, those running first \
    and those waiting to start last. `logic state_machine <name>` shows one";

  type Availability = Development;
  type Arguments = GameLogicQuestsArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicQuestsCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicQuestsArguments) -> ConsoleReply {
    line.ask(GameStateMachineListRead {
      text: arguments.text,
      rows: GameStateMachineListRead::ROWS,
      is_of_quests: true,
    })
  }
}
