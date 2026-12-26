use xrf_game_command::{CommandDeclaration, CommandNoArguments, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `stop`, X-Ray's `disconnect`: requests to stop the running or loading game. Available in release runs.
pub struct GameStopCommand;

impl CommandDeclaration for GameStopCommand {
  const NAME: &'static str = "stop";
  const ABOUT: &'static str = "stops the game running or loading, freeing it and its level, back to no game";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameStopCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.effects.push(GameServerEffect::Stop);

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("Stopping the game")]))
  }
}
