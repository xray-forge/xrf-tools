use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameEffectEventsReading, GameServerLine};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `effect_events`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlEffectEventsArguments {
  /// Id of the creature whose changes to list; every creature by default
  pub(crate) creature: Option<u64>,
  /// Lists only changes after this tick, such as the last `newestTick`. By default, lists every kept change
  pub(crate) after_tick: Option<u64>,
  /// Most changes to list, newest first, 50 by default
  #[argument(max = GameEffectEventsReading::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
}

/// `effect_events`: the history of effects, as `effects events` shows it.
pub(crate) struct GameControlEffectEventsRead;

impl CommandDeclaration for GameControlEffectEventsRead {
  const NAME: &'static str = "effect_events";
  const ABOUT: &'static str = "effects put on creatures, replaced, run out and removed, newest first, from the \
    last 1000 kept. To poll, pass the last `newestTick` as `after_tick`; when `restores` changes, a save was \
    loaded and the history started anew, so read without it";

  type Availability = Release;
  type Arguments = GameControlEffectEventsArguments;
}

impl GameReadDeclaration for GameControlEffectEventsRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlEffectEventsArguments) -> GameReadReply {
    GameReadReply::Now(match line.context.histories {
      Some(histories) => GameReadReply::encode(&GameEffectEventsReading::of(
        &histories.effects,
        arguments.creature,
        arguments.after_tick,
        arguments.rows.unwrap_or(GameEffectEventsReading::ROWS),
      )),
      None => Err(String::from(GameServerLine::NO_GAME)),
    })
  }
}
