use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::GameNavigationRead;
use xrf_math::glam::Vec3;

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `navigation`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlNavigationArguments {
  /// Place to look at, in metres in engine space; where the player stands by default
  pub(crate) point: Option<[f32; 3]>,
}

/// `navigation`: the navigation mesh's polygon under a point.
pub(crate) struct GameControlNavigationRead;

impl CommandDeclaration for GameControlNavigationRead {
  const NAME: &'static str = "navigation";
  const ABOUT: &'static str = "the navigation mesh's polygon under a point or nearest to it: its corners, the \
    polygons a step leads to and the links that start on it";

  type Availability = Release;
  type Arguments = GameControlNavigationArguments;
}

impl GameReadDeclaration for GameControlNavigationRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlNavigationArguments) -> GameReadReply {
    line.ask(
      GameNavigationRead {
        point: arguments.point.map(Vec3::from_array),
      },
      |report| GameReadReply::encode(&report),
    )
  }
}
