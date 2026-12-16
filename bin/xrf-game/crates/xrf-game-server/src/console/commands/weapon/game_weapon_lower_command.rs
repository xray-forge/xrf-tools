use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon lower`, a verb of the weapon group: lowers the drawn firearm's sights, as its aim key let up does, through
/// the loop.
pub(crate) struct GameWeaponLowerCommand;

impl CommandDeclaration for GameWeaponLowerCommand {
  const NAME: &'static str = "lower";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "lowers the sights, as the aim key let up does";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponLowerCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(line, WeaponCommand::Aim { is_down: false }, "The sights are lowered")
  }
}
