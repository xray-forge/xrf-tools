use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::logic::game_event_list_read::GameEventListRead;

/// Arguments of `logic events`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicEventsArguments {
  /// Part of the names of the events; every event without it
  pub(crate) text: Option<String>,
}

/// `logic events [text]`: lists the events that rules, state machines and script handlers can wait for. Development
/// runs only.
pub(crate) struct GameLogicEventsCommand;

impl CommandDeclaration for GameLogicEventsCommand {
  const NAME: &'static str = "events";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "lists the events that rules, state machines and script handlers can wait for, at most \
    50: the fields of each, whether the game or an action emits it, whether anything waits for it, and \
    how many are still to be told";

  type Availability = Development;
  type Arguments = GameLogicEventsArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicEventsCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicEventsArguments) -> ConsoleReply {
    line.ask(GameEventListRead { text: arguments.text })
  }
}
