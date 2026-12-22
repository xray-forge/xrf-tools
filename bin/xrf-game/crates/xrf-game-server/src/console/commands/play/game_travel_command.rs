use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_loop::GameLoop;

use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// What `travel` takes: the level of the game graph to move to.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameTravelArguments {
  /// A level of the game graph of the game played, by its name in any case
  #[argument(supplied = GameTravelCommand::LEVELS)]
  pub(crate) level: String,
}

/// `travel <level>`, X-Ray's `jump_to_level`: asks play to move the game played to a level of its game graph, its word
/// held to the graph's levels the server's line lists while a game runs. Refused with no game played and while one
/// replays a recording, which enters its own levels.
pub(crate) struct GameTravelCommand;

impl GameTravelCommand {
  /// The supplied list of the game graph's levels, which the server's line lists while a game runs.
  pub(crate) const LEVELS: &'static str = "levels";
}

impl CommandDeclaration for GameTravelCommand {
  const NAME: &'static str = "travel";
  const ABOUT: &'static str = "moves the game played to a level of its game graph, holding it while the level loads; \
    the actor arrives where X-Ray's jump_to_level puts it, on the level's vertex nearest along the graph from where it \
    stands";

  type Availability = Development;
  type Arguments = GameTravelArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameTravelCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameTravelArguments) -> ConsoleReply {
    let GameTravelArguments { level } = arguments;

    if !line.is_played {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "No game is played: {} moves a game once it plays",
        Self::NAME
      )));
    }

    if line.is_loading {
      return ConsoleReply::Now(ConsoleAnswer::fail(
        "The game is moving to a level already: travel again once it is there",
      ));
    }

    if line.get_loop().is_some_and(GameLoop::is_replaying) {
      return ConsoleReply::Now(ConsoleAnswer::fail(
        "The game replays a recording, which enters its own levels",
      ));
    }

    let answer: String = format!("Moving to level '{level}'");

    line.effects.push(GameServerEffect::JumpToLevel { level });

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![answer]))
  }
}
