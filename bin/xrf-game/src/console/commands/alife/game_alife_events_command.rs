use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_wire::GameReadSubject;

use crate::console::commands::alife::game_alife_commands::GameAlifeCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;

/// What `alife events` takes: how many of the newest events to show.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameAlifeEventsArguments {
  /// The events to show, newest first; 50 unless given, 200 at most
  #[argument(max = GameReadSubject::MOST_ROWS)]
  pub(crate) count: Option<u64>,
}

/// `alife events [count]`, a verb of the A-Life group: lists the newest events of the history presentation keeps,
/// within the bridge `events` read's bounds. A read, so a development build's.
pub(crate) struct GameAlifeEventsCommand;

impl CommandDeclaration for GameAlifeEventsCommand {
  const NAME: &'static str = "events";
  const GROUP: Option<&'static str> = Some(GameAlifeCommands::ALIFE);
  const ABOUT: &'static str = "what A-Life told, the newest first, an event a line with the tick that told it and its \
    object's id: 50 unless counted, 200 at most, of the last 5000 the game keeps";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GameAlifeEventsArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameAlifeEventsCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameAlifeEventsArguments) -> ConsoleReply {
    let rows: usize = arguments.count.map_or(GameAlifeEventsReading::ROWS, |rows| {
      usize::try_from(rows).unwrap_or(usize::MAX)
    });

    ConsoleReply::Now(
      state.with_alife_history(|history| {
        ConsoleAnswer::succeed(GameAlifeEventsReading::of(history, None, rows).describe())
      }),
    )
  }
}
