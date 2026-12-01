#[cfg(feature = "mcp")]
use std::str::SplitWhitespace;

#[cfg(feature = "mcp")]
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_console::{ConsoleCommand, ConsoleRegistry};
#[cfg(feature = "mcp")]
use xrf_game_mcp::GameReadSubject;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::alife::game_alife_read::GameAlifeRead;
#[cfg(feature = "mcp")]
use crate::read::find::game_find_read::GameFindRead;

/// The console's commands for A-Life and its objects, each a read of its state between two of the loop's ticks.
pub(crate) struct GameAlifeCommands;

impl GameAlifeCommands {
  /// Puts A-Life's commands into `registry`: `find` only where the control endpoint is built, as its bounds are the
  /// bridge's `find` read's, which the line is held to in the same words.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "alife_status",
      "",
      "where A-Life stands: its objects online and in squads, its distances, its last update",
      |state: &mut GameConsoleState<'_>, _| state.ask(GameAlifeRead::STATUS),
    ));
    #[cfg(feature = "mcp")]
    registry.register(ConsoleCommand::new(
      "find",
      "<text> [count]",
      "finds the objects whose name, section, class or story id holds the text, ignoring case, or whose id it is, on \
       any level, online or not: those on the actor's level nearest first, then the rest by id; 50 unless counted, \
       200 at most",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::find(state, argument.unwrap_or_default()),
    ));
  }

  /// Finds what `line` names, one word to look for and a count, as the bridge's `find` read does and held to its
  /// bounds by its own check.
  #[cfg(feature = "mcp")]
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
