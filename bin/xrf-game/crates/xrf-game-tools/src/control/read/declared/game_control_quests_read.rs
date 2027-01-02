use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameAlifeRead, GameFindRead, GameStateMachineListRead};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `quests`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlQuestsArguments {
  /// Most quests to list, 50 by default
  #[argument(max = GameAlifeRead::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
  /// Part of the names of the quests; every one without it
  #[argument(rest, most = GameFindRead::MOST_TEXT_CHARS)]
  pub(crate) text: Option<String>,
}

/// `quests`: the quests among the world's state machines.
pub(crate) struct GameControlQuestsRead;

impl CommandDeclaration for GameControlQuestsRead {
  const NAME: &'static str = "quests";
  const ABOUT: &'static str = "quests: the state each is in and for how long, those running first and those waiting to \
    start last. `state_machine` shows one";

  type Availability = Release;
  type Arguments = GameControlQuestsArguments;
}

impl GameReadDeclaration for GameControlQuestsRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlQuestsArguments) -> GameReadReply {
    line.ask(
      GameStateMachineListRead {
        text: arguments.text,
        rows: arguments.rows.unwrap_or(GameStateMachineListRead::ROWS),
        is_of_quests: true,
      },
      |report| GameReadReply::encode(&report),
    )
  }
}
