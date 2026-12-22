use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameAlifeRead, GameCreatureFallsRead};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// What `falls` takes: how many creatures to list.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlFallsArguments {
  /// Rows of creatures down or worn, 50 unless given
  #[argument(max = GameAlifeRead::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
}

/// `falls`: creatures off their feet or worn down by hits as their panel shows them.
pub(crate) struct GameControlFallsRead;

impl CommandDeclaration for GameControlFallsRead {
  const NAME: &'static str = "falls";
  const ABOUT: &'static str = "the creatures knocked down, dead or worn down by hits, and those nearest the player: \
    what each does, how fast it goes, by which motion it gets up and how near it is to staggering";

  type Availability = Release;
  type Arguments = GameControlFallsArguments;
}

impl GameReadDeclaration for GameControlFallsRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlFallsArguments) -> GameReadReply {
    line.ask(
      GameCreatureFallsRead {
        rows: arguments.rows.unwrap_or(GameCreatureFallsRead::PANEL.rows),
      },
      |report| GameReadReply::encode(&report),
    )
  }
}
