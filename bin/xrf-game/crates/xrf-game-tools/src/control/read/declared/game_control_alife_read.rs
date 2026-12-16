use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameAlifeRead, GameAlifeReading};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// What `alife` takes: how many objects and squads to list.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlAlifeArguments {
  /// Rows of online objects and of squads, 50 unless given
  #[argument(max = GameAlifeRead::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
}

/// `alife`: A-Life as its panel shows it.
pub(crate) struct GameControlAlifeRead;

impl CommandDeclaration for GameControlAlifeRead {
  const NAME: &'static str = "alife";
  const ABOUT: &'static str = "A-Life's state and the online objects and squads nearest the player";

  type Availability = Release;
  type Arguments = GameControlAlifeArguments;
}

impl GameReadDeclaration for GameControlAlifeRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlAlifeArguments) -> GameReadReply {
    line.ask(
      GameAlifeRead {
        rows: arguments.rows.unwrap_or(GameAlifeRead::PANEL.rows),
      },
      |report| GameReadReply::encode(&GameAlifeReading::of(&report)),
    )
  }
}
