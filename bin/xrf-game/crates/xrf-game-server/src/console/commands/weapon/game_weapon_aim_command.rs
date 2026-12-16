use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon aim`, a verb of the weapon group: raises the drawn firearm's sights as its aim key held down does, held
/// until `weapon lower`, through the loop.
pub(crate) struct GameWeaponAimCommand;

impl CommandDeclaration for GameWeaponAimCommand {
  const NAME: &'static str = "aim";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "raises the sights as its key does, held until weapon lower";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponAimCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(line, WeaponCommand::Aim { is_down: true }, "The sights are raised")
  }
}
