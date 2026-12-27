use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `noclip`: switches the player between walking and flying through everything. Goes through the loop, so it is
/// recorded, and refused during replays.
pub struct GameNoclipCommand;

impl CommandDeclaration for GameNoclipCommand {
  const NAME: &'static str = "noclip";
  const ABOUT: &'static str = "switches between walking and flying through everything";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameNoclipCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.send(GameCommandKind::World(GameWorldCommand::Noclip), "Movement switched")
  }
}
