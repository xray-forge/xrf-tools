use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::facts::game_fact_commands::GameFactCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::facts::game_fact_test_read::GameFactTestRead;

/// Arguments of `facts test`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameFactTestArguments {
  /// Condition over facts, such as robbed and not (brought >= 3)
  #[argument(rest)]
  pub(crate) condition: String,
}

/// `facts test <condition>`: shows whether a condition over the world's facts holds. Changes nothing. Development runs
/// only.
pub(crate) struct GameFactTestCommand;

impl CommandDeclaration for GameFactTestCommand {
  const NAME: &'static str = "test";
  const GROUP: Option<&'static str> = Some(GameFactCommands::FACTS);
  const ABOUT: &'static str = "shows whether a condition over the world's facts holds now, with the value each part \
    of it reads. It takes and, or, not, brackets, comparisons such as brought >= 3 and wanted == none, and chance(0.3)";

  type Availability = Development;
  type Arguments = GameFactTestArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameFactTestCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameFactTestArguments) -> ConsoleReply {
    line.ask(GameFactTestRead {
      condition: arguments.condition,
    })
  }
}
