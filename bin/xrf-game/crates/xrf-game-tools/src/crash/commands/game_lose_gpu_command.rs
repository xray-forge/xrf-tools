use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;

/// `lose_gpu`: drops the renderer's GPU on purpose, to check the report of a lost one.
pub(crate) struct GameLoseGpuCommand;

impl CommandDeclaration for GameLoseGpuCommand {
  const NAME: &'static str = "lose_gpu";
  const ABOUT: &'static str = "drops the GPU on purpose, as a driver reset does, to check the report of a lost GPU. The \
    renderer starts again and streams the level anew";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameLoseGpuCommand {
  fn run(line: &mut GameToolsLine<'_>, _arguments: CommandNoArguments) -> ConsoleReply {
    log::warn!("Losing the GPU on purpose");
    line.panels.lose_gpu();

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("The renderer loses its GPU")]))
  }
}
