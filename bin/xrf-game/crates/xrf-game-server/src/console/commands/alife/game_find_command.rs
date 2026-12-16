use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::find::game_find_read::GameFindRead;

/// What `find` takes: the text to look for and how many objects to show.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameFindArguments {
  /// Part of a name, section, class or story id, ignoring case, or an id
  #[argument(most = GameFindRead::MOST_TEXT_CHARS)]
  pub(crate) text: String,
  /// The objects to show; 50 unless given, 200 at most
  #[argument(max = GameFindRead::MOST_ROWS)]
  pub(crate) count: Option<u64>,
}

/// `find <text> [count]`: finds objects by name, section, class, story id or id, read between two ticks within the
/// bridge `find` read's bounds and wording. A read, so a development run's.
pub(crate) struct GameFindCommand;

impl CommandDeclaration for GameFindCommand {
  const NAME: &'static str = "find";
  const ABOUT: &'static str = "finds the objects whose name, section, class or story id holds the text, ignoring case, \
    or whose id it is, on any level, online or not: those on the actor's level nearest first, then the rest by id; 50 \
    unless counted, 200 at most";

  type Availability = Development;
  type Arguments = GameFindArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameFindCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameFindArguments) -> ConsoleReply {
    let rows: usize = arguments
      .count
      .map_or(GameFindRead::ROWS, |rows| usize::try_from(rows).unwrap_or(usize::MAX));

    line.ask(GameFindRead {
      text: arguments.text,
      rows,
    })
  }
}
