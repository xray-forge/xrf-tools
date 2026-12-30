use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::commands::effects::game_effect_commands::GameEffectCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::events::game_effect_events_reading::GameEffectEventsReading;

/// Arguments of `effects events`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameEffectEventsArguments {
  /// Number of changes to list, newest first; 50 by default, at most 200
  #[argument(max = GameEffectEventsReading::MOST_ROWS)]
  pub(crate) count: Option<u64>,
  /// Id of the creature, as `find` shows it; every creature by default
  pub(crate) creature: Option<u64>,
}

/// `effects events [count] [creature]`: lists the newest changes of effects, within the bounds of the bridge
/// `effect_events` read. Development runs only.
pub(crate) struct GameEffectEventsCommand;

impl CommandDeclaration for GameEffectEventsCommand {
  const NAME: &'static str = "events";
  const GROUP: Option<&'static str> = Some(GameEffectCommands::EFFECTS);
  const ABOUT: &'static str = "lists the effects put on creatures, replaced, run out and removed, newest first, each \
    with its tick, creature and cause: 50 by default and at most 200, of the last 1000 kept";

  type Availability = Development;
  type Arguments = GameEffectEventsArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameEffectEventsCommand {
  fn run(
    line: &mut GameServerLine<'_>,
    GameEffectEventsArguments { count, creature }: GameEffectEventsArguments,
  ) -> ConsoleReply {
    let rows: usize = count.map_or(GameEffectEventsReading::ROWS, |rows| {
      usize::try_from(rows).unwrap_or(usize::MAX)
    });

    ConsoleReply::Now(line.with_histories(|histories| {
      ConsoleAnswer::succeed(GameEffectEventsReading::of(&histories.effects, creature, None, rows).describe())
    }))
  }
}
