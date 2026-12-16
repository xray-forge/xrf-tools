use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameAlifeEventsReading, GameServerLine};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// What `events` takes: the tick they are read after and how many to list.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlEventsArguments {
  /// Only those told at a later tick, as a `newestTick` gave it, every one kept unless given
  pub(crate) after_tick: Option<u64>,
  /// Events listed, the newest first, 50 unless given
  #[argument(max = GameAlifeEventsReading::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
}

/// `events`: the A-Life history presentation keeps, as the A-Life panel shows it.
pub(crate) struct GameControlEventsRead;

impl CommandDeclaration for GameControlEventsRead {
  const NAME: &'static str = "events";
  const ABOUT: &'static str = "A-Life's events, newest first, from the last 5000 kept: to poll, pass the last \
    `newestTick` as `after_tick`";

  type Availability = Release;
  type Arguments = GameControlEventsArguments;
}

impl GameReadDeclaration for GameControlEventsRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlEventsArguments) -> GameReadReply {
    GameReadReply::Now(match line.context.alife_history {
      Some(history) => GameReadReply::encode(&GameAlifeEventsReading::of(
        history,
        arguments.after_tick,
        arguments.rows.unwrap_or(GameAlifeEventsReading::ROWS),
      )),
      None => Err(String::from(GameServerLine::NO_GAME)),
    })
  }
}
