use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::find::game_find_read::GameFindRead;

/// Arguments of `find`: the text to look for and the number of objects to show.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameFindArguments {
  /// Id, or part of a name, section, class or story id, ignoring case
  #[argument(most = GameFindRead::MOST_TEXT_CHARS)]
  pub(crate) text: String,
  /// Number of objects to list; 50 by default, at most 200
  #[argument(max = GameFindRead::MOST_ROWS)]
  pub(crate) count: Option<u64>,
}

/// `find <text> [count]`: finds objects by name, section, class, story id or id, within the bounds of the bridge `find`
/// read. Development runs only.
pub(crate) struct GameFindCommand;

impl CommandDeclaration for GameFindCommand {
  const NAME: &'static str = "find";
  const ABOUT: &'static str = "finds objects by id, or by part of their name, section, class or story id, ignoring \
    case, on any level, online or offline. Lists those on the actor's level first, nearest first, then the rest by \
    id: 50 by default and at most 200";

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
