use xrf_game_command::{CommandDeclaration, CommandNoArguments, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `quit`: asks play to quit the game. Release, as the menu's Quit runs it.
pub struct GameQuitCommand;

impl CommandDeclaration for GameQuitCommand {
  const NAME: &'static str = "quit";
  const ABOUT: &'static str = "quits the game";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameQuitCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.effects.push(GameServerEffect::Quit);

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("Quitting")]))
  }
}
