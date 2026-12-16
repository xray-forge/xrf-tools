use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_objects::ObjectId;
use xrf_game_server::{GameInspectRead, GameInspectReading, GameInspectTarget};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// What `object` takes: the object's id.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlObjectArguments {
  /// The object's id, as a `find` or `alife` row gives it and the console's `inspect` takes it
  pub(crate) object_id: u64,
}

/// `object`: one object's record, as the inspector shows it.
pub(crate) struct GameControlObjectRead;

impl CommandDeclaration for GameControlObjectRead {
  const NAME: &'static str = "object";
  const ABOUT: &'static str = "one object's record, by the id `find` and `alife` give";

  type Availability = Release;
  type Arguments = GameControlObjectArguments;
}

impl GameReadDeclaration for GameControlObjectRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlObjectArguments) -> GameReadReply {
    let object_id: u64 = arguments.object_id;

    match ObjectId::of_raw(object_id) {
      Some(id) => line.ask(
        GameInspectRead {
          target: GameInspectTarget::Id(id),
        },
        |report| match &report.object {
          Some(object) => GameReadReply::encode(&GameInspectReading::of(object)),
          None => Err(report.describe_absent()),
        },
      ),
      None => GameReadReply::Now(Err(format!("{object_id} is no object id"))),
    }
  }
}
