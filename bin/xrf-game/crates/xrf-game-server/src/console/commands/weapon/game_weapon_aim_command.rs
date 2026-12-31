use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon aim`: raises the drawn weapon's sights or holds its throw back, as its held aim key does, until
/// `weapon lower`.
pub(crate) struct GameWeaponAimCommand;

impl CommandDeclaration for GameWeaponAimCommand {
  const NAME: &'static str = "aim";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "raises the sights, readies a grenade and holds the throw back, or stabs with a knife, as its key does, until \
     `weapon lower`";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponAimCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(line, WeaponCommand::Aim { is_down: true }, "The aim is held")
  }
}
