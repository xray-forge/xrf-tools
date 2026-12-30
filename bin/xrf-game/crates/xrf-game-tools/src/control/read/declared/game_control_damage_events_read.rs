use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameDamageEventsReading, GameServerLine};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `damage_events`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlDamageEventsArguments {
  /// Id of the creature hit; every creature by default
  pub(crate) creature: Option<u64>,
  /// Lists only hits after this tick, such as the last `newestTick`. By default, lists every kept hit
  pub(crate) after_tick: Option<u64>,
  /// Most hits to list, newest first, 50 by default
  #[argument(max = GameDamageEventsReading::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
}

/// `damage_events`: the history of hits taken, as `damage events` shows it.
pub(crate) struct GameControlDamageEventsRead;

impl CommandDeclaration for GameControlDamageEventsRead {
  const NAME: &'static str = "damage_events";
  const ABOUT: &'static str = "hits that creatures took, newest first, from the last 1000 kept: attacker, weapon, \
    bone, the power after each stage that changed it (`steps`, with the worn items that took part) and the harm. \
    By `targetState`, a `spared` creature lost none of the health, and a `dead` one lost none and was not wounded. To \
    poll, pass the last `newestTick` as `after_tick`; when `restores` changes, a save was loaded and the history \
    started anew, so read without it";

  type Availability = Release;
  type Arguments = GameControlDamageEventsArguments;
}

impl GameReadDeclaration for GameControlDamageEventsRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlDamageEventsArguments) -> GameReadReply {
    GameReadReply::Now(match line.context.histories {
      Some(histories) => GameReadReply::encode(&GameDamageEventsReading::of(
        &histories.damage,
        arguments.creature,
        arguments.after_tick,
        arguments.rows.unwrap_or(GameDamageEventsReading::ROWS),
      )),
      None => Err(String::from(GameServerLine::NO_GAME)),
    })
  }
}
