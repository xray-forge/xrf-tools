use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::commands::damage::game_damage_commands::GameDamageCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::events::game_damage_events_reading::GameDamageEventsReading;

/// Arguments of `damage events`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameDamageEventsArguments {
  /// Number of hits to list, newest first; 50 by default, at most 200
  #[argument(max = GameDamageEventsReading::MOST_ROWS)]
  pub(crate) count: Option<u64>,
  /// Id of the creature hit, as `find` shows it; every creature by default
  pub(crate) creature: Option<u64>,
}

/// `damage events [count] [creature]`: lists the newest hits that creatures took, within the bounds of the bridge
/// `damage_events` read. Development runs only.
pub(crate) struct GameDamageEventsCommand;

impl CommandDeclaration for GameDamageEventsCommand {
  const NAME: &'static str = "events";
  const GROUP: Option<&'static str> = Some(GameDamageCommands::DAMAGE);
  const ABOUT: &'static str = "lists the hits that creatures took, newest first, each with its attacker, the power \
    after every stage that changed it, and what it did: 50 by default and at most 200, of the last 1000 kept";

  type Availability = Development;
  type Arguments = GameDamageEventsArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameDamageEventsCommand {
  fn run(
    line: &mut GameServerLine<'_>,
    GameDamageEventsArguments { count, creature }: GameDamageEventsArguments,
  ) -> ConsoleReply {
    let rows: usize = count.map_or(GameDamageEventsReading::ROWS, |rows| {
      usize::try_from(rows).unwrap_or(usize::MAX)
    });

    ConsoleReply::Now(line.with_histories(|histories| {
      ConsoleAnswer::succeed(GameDamageEventsReading::of(&histories.damage, creature, None, rows).describe())
    }))
  }
}
