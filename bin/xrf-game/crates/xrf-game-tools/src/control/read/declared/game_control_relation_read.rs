use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::GameObjectRelationRead;

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `relation`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlRelationArguments {
  /// Id of the creature or squad, as `find` and `alife` list it, its placement key or its story id
  pub(crate) object: String,
  /// The other one, named the same way; the player by default
  pub(crate) other: Option<String>,
}

/// `relation`: how two creatures or squads regard each other, as `relations object` shows it.
pub(crate) struct GameControlRelationRead;

impl CommandDeclaration for GameControlRelationRead {
  const NAME: &'static str = "relation";
  const ABOUT: &'static str = "how a creature or squad and the player, or another one, regard each other: \
    `toOther` and `fromOther`, each with its `value`, `level`, `attitude` and the `source` that decides it. Two with a \
    `faction` are judged by it, and others by `species`; null where nothing tells";

  type Availability = Release;
  type Arguments = GameControlRelationArguments;
}

impl GameReadDeclaration for GameControlRelationRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlRelationArguments) -> GameReadReply {
    match GameObjectRelationRead::parse(&arguments.object, arguments.other.as_deref()) {
      Ok(read) => line.ask(read, |report| GameReadReply::encode(&report?)),
      Err(reason) => GameReadReply::Now(Err(reason)),
    }
  }
}
