use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::GameFindRead;

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `find`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlFindArguments {
  /// Most objects to list, 50 by default
  #[argument(max = GameFindRead::MOST_ROWS)]
  pub(crate) rows: Option<usize>,
  /// Id, or part of a name, section, class, placement key or story id, ignoring case. Must not be blank
  #[argument(rest, most = GameFindRead::MOST_TEXT_CHARS)]
  pub(crate) text: String,
}

/// `find`: the registry's objects matching a text, as the console's `find` lists them.
pub(crate) struct GameControlFindRead;

impl GameControlFindRead {
  /// Refusal of a blank text, which would match every object.
  pub(crate) const BLANK: &'static str = "a find needs a text to look for: part of a name, section, class, placement key or story id, or \
     an id";
}

impl CommandDeclaration for GameControlFindRead {
  const NAME: &'static str = "find";
  const ABOUT: &'static str = "objects by text or id on any level; those on the actor's level first, by distance";

  type Availability = Release;
  type Arguments = GameControlFindArguments;
}

impl GameReadDeclaration for GameControlFindRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlFindArguments) -> GameReadReply {
    let GameControlFindArguments { rows, text } = arguments;

    if text.trim().is_empty() {
      return GameReadReply::Now(Err(String::from(Self::BLANK)));
    }

    line.ask(
      GameFindRead {
        text,
        rows: rows.unwrap_or(GameFindRead::ROWS),
      },
      |report| GameReadReply::encode(&report),
    )
  }
}
