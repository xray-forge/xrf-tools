use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_mcp::GameReadSubject;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::find::game_find_read::GameFindRead;

/// The console's commands for A-Life and its objects: reads of its state between two of the loop's ticks, and of the
/// history of what it told, which presentation keeps.
pub(crate) struct GameAlifeCommands;

impl GameAlifeCommands {
  /// Puts A-Life's commands into `registry`: `find` is held to the bridge's `find` read's bounds, in the same words.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "alife_status",
      "",
      "where A-Life stands: its objects online and in squads, its distances, its last update",
      |state: &mut GameConsoleState<'_>, _| state.ask(GameAlifeRead::STATUS),
    ));
    registry.register(ConsoleCommand::new(
      "find",
      "<text> [count]",
      "finds the objects whose name, section, class or story id holds the text, ignoring case, or whose id it is, on \
       any level, online or not: those on the actor's level nearest first, then the rest by id; 50 unless counted, \
       200 at most",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::find(state, argument.unwrap_or_default()),
    ));
    registry.register(ConsoleCommand::new(
      "alife_events",
      "[count]",
      "what A-Life told, the newest first, an event a line with the tick that told it and its object's id: 50 unless \
       counted, 200 at most, of the last 5000 the game keeps",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::list_events(state, argument.unwrap_or_default()),
    ));
  }

  /// Lists the newest events of A-Life's history, as many as `line` counts, held to the bridge's `events` read's
  /// bounds by its own check.
  fn list_events(state: &GameConsoleState<'_>, line: &str) -> ConsoleAnswer {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let rows: Option<u64> = match words.next() {
      None => None,
      Some(word) => match word.parse::<u64>() {
        Ok(rows) => Some(rows),
        Err(_) => return ConsoleAnswer::fail(format!("'{word}' is no count: give a whole number of events")),
      },
    };

    if let Some(word) = words.next() {
      return ConsoleAnswer::fail(format!("'{word}' is more than alife_events takes: a count alone"));
    }

    if let Some(reason) = (GameReadSubject::Events { after_tick: None, rows }).check() {
      return ConsoleAnswer::fail(reason);
    }

    let rows: usize = rows.map_or(GameAlifeEventsReading::ROWS, |rows| {
      usize::try_from(rows).unwrap_or(usize::MAX)
    });

    state
      .with_alife_history(|history| ConsoleAnswer::succeed(GameAlifeEventsReading::of(history, None, rows).describe()))
  }

  /// Finds what `line` names, one word to look for and a count, as the bridge's `find` read does and held to its
  /// bounds by its own check.
  fn find(state: &GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let text: String = words.next().map(str::to_owned).unwrap_or_default();
    let rows: Option<u64> = match words.next() {
      None => None,
      Some(word) => match word.parse::<u64>() {
        Ok(rows) => Some(rows),
        Err(_) => {
          return ConsoleReply::Now(ConsoleAnswer::fail(format!(
            "'{word}' is no count: give a whole number of rows"
          )));
        }
      },
    };

    if let Some(word) = words.next() {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{word}' is more than find takes: one word to look for, then a count"
      )));
    }

    let subject: GameReadSubject = GameReadSubject::Find {
      text: text.clone(),
      rows,
    };

    if let Some(reason) = subject.check() {
      return ConsoleReply::Now(ConsoleAnswer::fail(reason));
    }

    state.ask(GameFindRead {
      text,
      rows: rows.map_or(GameFindRead::ROWS, |rows| usize::try_from(rows).unwrap_or(usize::MAX)),
    })
  }
}
