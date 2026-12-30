use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon zoom_out`: zooms the sight aimed through out by a step, where it zooms, as its key does.
pub(crate) struct GameWeaponZoomOutCommand;

impl CommandDeclaration for GameWeaponZoomOutCommand {
  const NAME: &'static str = "zoom_out";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "zooms the sight aimed through out by a step, as its key does";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponZoomOutCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(line, WeaponCommand::Zoom { is_in: false }, "The sight zooms out")
  }
}
