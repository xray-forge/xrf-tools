use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameInspectRead, GameInspectReading, GameObjectReference};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `object`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlObjectArguments {
  /// Id of the object, as `find` and `alife` list it, its placement key or its story id
  pub(crate) object: String,
}

/// `object`: one object's record, as the inspector shows it.
pub(crate) struct GameControlObjectRead;

impl CommandDeclaration for GameControlObjectRead {
  const NAME: &'static str = "object";
  const ABOUT: &'static str = "record of one object, by its id from `find` or `alife`, its placement key \
    or its story id. A creature online also has its `effects`, whose `remainingS` runs on their \
    `clock`, and its `attributes`. A weapon has its `attacks`, each value of the next shot or strike with the \
    `sources` that make it so; one not `isInUse` lacks the holder's share of the dispersion";

  type Availability = Release;
  type Arguments = GameControlObjectArguments;
}

impl GameReadDeclaration for GameControlObjectRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlObjectArguments) -> GameReadReply {
    match GameObjectReference::parse(&arguments.object) {
      Ok(target) => line.ask(GameInspectRead { target }, |report| match &report.object {
        Some(object) => GameReadReply::encode(&GameInspectReading::of(object)),
        None => Err(report.target.describe_missing()),
      }),
      Err(reason) => GameReadReply::Now(Err(reason)),
    }
  }
}
