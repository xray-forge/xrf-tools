use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameAlifeEventsReading, GameServerLine};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `events`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlEventsArguments {
  /// Lists only events after this tick, such as the last `newestTick`. By default, lists every kept event
  pub(crate) after_tick: Option<u64>,
  /// Most events to list, newest first, 50 by default
  #[argument(max = GameAlifeEventsReading::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
}

/// `events`: the A-Life history, as the A-Life panel shows it.
pub(crate) struct GameControlEventsRead;

impl CommandDeclaration for GameControlEventsRead {
  const NAME: &'static str = "events";
  const ABOUT: &'static str = "A-Life's events, newest first, from the last 5000 kept. To poll, pass the last \
    `newestTick` as `after_tick`; when `restores` changes, a save was loaded and the history started anew, so \
    read without it";

  type Availability = Release;
  type Arguments = GameControlEventsArguments;
}

impl GameReadDeclaration for GameControlEventsRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlEventsArguments) -> GameReadReply {
    GameReadReply::Now(match line.context.histories {
      Some(histories) => GameReadReply::encode(&GameAlifeEventsReading::of(
        &histories.alife,
        arguments.after_tick,
        arguments.rows.unwrap_or(GameAlifeEventsReading::ROWS),
      )),
      None => Err(String::from(GameServerLine::NO_GAME)),
    })
  }
}
