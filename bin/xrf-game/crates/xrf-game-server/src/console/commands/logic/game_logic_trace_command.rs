use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::logic::game_rule_trace_read::GameRuleTraceRead;

/// Arguments of `logic trace`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicTraceArguments {
  /// Part of the names of the rules; every rule without it
  pub(crate) text: Option<String>,
}

/// `logic trace [text]`: shows the latest firings of the world's rules. Development runs only.
pub(crate) struct GameLogicTraceCommand;

impl CommandDeclaration for GameLogicTraceCommand {
  const NAME: &'static str = "trace";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "shows the latest 20 firings of the world's rules, newest first: what woke the rule, what its \
    condition read, and whether each action was done";

  type Availability = Development;
  type Arguments = GameLogicTraceArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicTraceCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicTraceArguments) -> ConsoleReply {
    line.ask(GameRuleTraceRead { text: arguments.text })
  }
}
