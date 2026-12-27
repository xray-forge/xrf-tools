use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::logic::game_logic_stats_read::GameLogicStatsRead;

/// Arguments of `logic stats`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicStatsArguments {
  /// Part of the names of the rules and state machines; every one without it
  pub(crate) text: Option<String>,
}

/// `logic stats [text]`: shows how much work the world's logic gives. Development runs only.
pub(crate) struct GameLogicStatsCommand;

impl CommandDeclaration for GameLogicStatsCommand {
  const NAME: &'static str = "stats";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "shows how often the world's rules and the transitions of its state machines were \
    triggered, evaluated and fired since the game's start or load: all together, then the 20 evaluated most";

  type Availability = Development;
  type Arguments = GameLogicStatsArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicStatsCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicStatsArguments) -> ConsoleReply {
    line.ask(GameLogicStatsRead { text: arguments.text })
  }
}
