use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::commands::play::game_travel_command::GameTravelCommand;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// What `preload` takes: the level of the game graph to keep loaded.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GamePreloadArguments {
  /// A level of the game graph of the game played, by its name in any case
  #[argument(supplied = GameTravelCommand::LEVELS)]
  pub(crate) level: String,
}

/// `preload <level>`: asks play to read a level of the game graph while the game plays on and keep it loaded beside the
/// level played, in place of any level preloaded before. Refused with no game played.
pub(crate) struct GamePreloadCommand;

impl CommandDeclaration for GamePreloadCommand {
  const NAME: &'static str = "preload";
  const ABOUT: &'static str = "reads a level of the game graph while the game plays on and keeps it loaded beside the \
    level played, in place of any level preloaded before";

  type Availability = Development;
  type Arguments = GamePreloadArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GamePreloadCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GamePreloadArguments) -> ConsoleReply {
    let GamePreloadArguments { level } = arguments;

    if !line.is_played {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "No game is played: {} reads a level once a game plays",
        Self::NAME
      )));
    }

    let answer: String = format!("Preloading level '{level}'");

    line.effects.push(GameServerEffect::PreloadLevel { level });

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![answer]))
  }
}
