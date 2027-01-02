use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameAlifeRead, GameFindRead, GameStateMachineListRead};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `state_machines`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlStateMachinesArguments {
  /// Most state machines to list, 50 by default
  #[argument(max = GameAlifeRead::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
  /// Part of the names of the state machines; every one without it
  #[argument(rest, most = GameFindRead::MOST_TEXT_CHARS)]
  pub(crate) text: Option<String>,
}

/// `state_machines`: the world's state machines, as their panel lists them.
pub(crate) struct GameControlStateMachinesRead;

impl CommandDeclaration for GameControlStateMachinesRead {
  const NAME: &'static str = "state_machines";
  const ABOUT: &'static str = "state machines of the world, quests among them: the state each is in and for how long, those \
    running first";

  type Availability = Release;
  type Arguments = GameControlStateMachinesArguments;
}

impl GameReadDeclaration for GameControlStateMachinesRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlStateMachinesArguments) -> GameReadReply {
    line.ask(
      GameStateMachineListRead {
        text: arguments.text,
        rows: arguments.rows.unwrap_or(GameStateMachineListRead::ROWS),
        is_of_quests: false,
      },
      |report| GameReadReply::encode(&report),
    )
  }
}
