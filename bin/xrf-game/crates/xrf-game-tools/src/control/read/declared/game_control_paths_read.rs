use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameAlifeRead, GameCreaturePathsRead};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// What `paths` takes: how many creatures to list.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlPathsArguments {
  /// Rows of creatures sent somewhere, 50 unless given
  #[argument(max = GameAlifeRead::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
}

/// `paths`: creatures sent somewhere as their panel shows them.
pub(crate) struct GameControlPathsRead;

impl CommandDeclaration for GameControlPathsRead {
  const NAME: &'static str = "paths";
  const ABOUT: &'static str = "how the creatures sent somewhere get on, and those nearest the player: who moves each, \
    where to, and who is in its way";

  type Availability = Release;
  type Arguments = GameControlPathsArguments;
}

impl GameReadDeclaration for GameControlPathsRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlPathsArguments) -> GameReadReply {
    line.ask(
      GameCreaturePathsRead {
        rows: arguments.rows.unwrap_or(GameCreaturePathsRead::PANEL.rows),
      },
      |report| GameReadReply::encode(&report),
    )
  }
}
