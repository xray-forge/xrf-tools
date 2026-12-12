use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_wire::GameReadSubject;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::find::game_find_read::GameFindRead;
use crate::state::game_command::GameCommand;
use crate::state::game_spawn_command::GameSpawnCommand;

/// Console commands for A-Life: state reads between loop ticks, the event history presentation keeps, and the spawn of
/// a monster through the loop.
pub(crate) struct GameAlifeCommands;

impl GameAlifeCommands {
  /// Registers A-Life commands; `find` uses the bridge `find` read's bounds and wording.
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
    registry.register(ConsoleCommand::new(
      "spawn",
      "<section>",
      "creates a monster or stalker of the section online 4 m ahead of the player, at full health, a stalker with a \
       specific character and its supplies; recorded and replayed, so refused during a replay",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::spawn(state, argument.unwrap_or_default()),
    ));
  }

  /// Sends the spawn of the one section `line` names to the loop.
  fn spawn(state: &GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let (Some(section), None) = (words.next(), words.next()) else {
      return ConsoleReply::Now(ConsoleAnswer::fail("spawn takes one section"));
    };

    state.send(
      GameCommand::Spawn(GameSpawnCommand {
        section: String::from(section),
      }),
      &format!("Spawned [{section}]"),
    )
  }

  /// Lists the newest A-Life events, as many as `line` asks, within the bridge `events` read's bounds.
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

  /// Finds objects matching `line`'s word, up to its count, as the bridge `find` read does and within its bounds.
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
