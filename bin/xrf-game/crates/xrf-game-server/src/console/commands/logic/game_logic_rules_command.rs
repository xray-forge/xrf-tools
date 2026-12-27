use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::logic::rule::game_rule_list_read::GameRuleListRead;

/// Arguments of `logic rules`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicRulesArguments {
  /// Part of the names of the rules; every rule without it
  pub(crate) text: Option<String>,
}

/// `logic rules [text]`: lists the world's rules. Development runs only.
pub(crate) struct GameLogicRulesCommand;

impl CommandDeclaration for GameLogicRulesCommand {
  const NAME: &'static str = "rules";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "lists the world's rules by name, at most 50: what wakes each, its condition, whether it runs \
    once and has, and its latest firing";

  type Availability = Development;
  type Arguments = GameLogicRulesArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicRulesCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicRulesArguments) -> ConsoleReply {
    line.ask(GameRuleListRead { text: arguments.text })
  }
}
