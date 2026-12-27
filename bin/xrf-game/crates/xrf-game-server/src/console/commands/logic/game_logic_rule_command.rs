use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::logic::rule::game_rule_read::GameRuleRead;

/// Arguments of `logic rule`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicRuleArguments {
  /// Name of the rule, as `logic rules` lists it
  pub(crate) name: String,
}

/// `logic rule <name>`: shows one rule and why it does not run. Development runs only.
pub(crate) struct GameLogicRuleCommand;

impl CommandDeclaration for GameLogicRuleCommand {
  const NAME: &'static str = "rule";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "shows a rule: what wakes it, the parts of its condition that do not hold now, its actions, \
    how often it was triggered and fired, and why the latest event did not fire it";

  type Availability = Development;
  type Arguments = GameLogicRuleArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicRuleCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicRuleArguments) -> ConsoleReply {
    line.ask(GameRuleRead { name: arguments.name })
  }
}
