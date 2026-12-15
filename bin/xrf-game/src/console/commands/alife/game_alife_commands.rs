use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_state::{GameCommand, GameSpawnCommand, GameWorldCommand};
use xrf_game_wire::GameReadSubject;

use crate::console::commands::alife::game_alife_command::GameAlifeCommand;
use crate::console::commands::alife::game_alife_events_command::GameAlifeEventsCommand;
use crate::console::commands::alife::game_alife_status_command::GameAlifeStatusCommand;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::find::game_find_read::GameFindRead;

/// Console commands for A-Life: state reads between loop ticks, the event history presentation keeps, and the spawn of
/// a monster through the loop.
pub(crate) struct GameAlifeCommands;

impl GameAlifeCommands {
  /// The A-Life group's name: `alife` shows where it stands, its verbs its status and its events.
  pub(crate) const ALIFE: &'static str = "alife";

  /// Registers A-Life commands; `find` uses the bridge `find` read's bounds and wording.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameAlifeCommand>());
    registry.register(ConsoleCommand::of::<GameAlifeStatusCommand>());
    registry.register(ConsoleCommand::of::<GameAlifeEventsCommand>());
    registry.register(ConsoleCommand::new(
      "find",
      "<text> [count]",
      "finds the objects whose name, section, class or story id holds the text, ignoring case, or whose id it is, on \
       any level, online or not: those on the actor's level nearest first, then the rest by id; 50 unless counted, \
       200 at most",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::find(state, argument.unwrap_or_default()),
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
      GameCommand::World(GameWorldCommand::Spawn(GameSpawnCommand {
        section: String::from(section),
      })),
      &format!("Spawned [{section}]"),
    )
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
