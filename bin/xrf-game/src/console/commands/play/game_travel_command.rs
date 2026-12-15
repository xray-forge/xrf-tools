use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::run::game_flow_stage::GameFlowStage;

/// What `travel` takes: the level of the game graph to move to.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameTravelArguments {
  /// A level of the game graph of the game played, by its name in any case
  #[argument(supplied = GameTravelCommand::LEVELS)]
  pub(crate) level: String,
}

/// `travel <level>`, X-Ray's `jump_to_level`: asks play to move the game played to a level of its game graph, its word
/// held to the graph's levels the console lists while a game runs. Refused with no game played and while one replays
/// a recording, which enters its own levels.
pub(crate) struct GameTravelCommand;

impl GameTravelCommand {
  /// The supplied list of the game graph's levels, which the console lists while a game runs.
  pub(crate) const LEVELS: &'static str = "levels";
}

impl CommandDeclaration for GameTravelCommand {
  const NAME: &'static str = "travel";
  const ABOUT: &'static str = "moves the game played to a level of its game graph, holding it while the level loads; \
    the actor arrives where X-Ray's jump_to_level puts it, on the level's vertex nearest along the graph from where it \
    stands";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameTravelArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameTravelCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameTravelArguments) -> ConsoleReply {
    let GameTravelArguments { level } = arguments;

    if state.flow != GameFlowStage::Playing {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "No game is played: {} moves a game once it plays",
        Self::NAME
      )));
    }

    if state.game.as_ref().is_some_and(|game| game.game_loop.is_replaying()) {
      return ConsoleReply::Now(ConsoleAnswer::fail(
        "The game replays a recording, which enters its own levels",
      ));
    }

    let answer: String = format!("Moving to level '{level}'");

    state.effects.push(GameConsoleEffect::JumpToLevel { level });

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![answer]))
  }
}
