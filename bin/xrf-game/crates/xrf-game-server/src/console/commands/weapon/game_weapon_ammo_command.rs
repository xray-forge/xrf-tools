use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon ammo`, a verb of the weapon group: reloads the drawn firearm with the next ammo type it takes, as its ammo
/// key does, through the loop.
pub(crate) struct GameWeaponAmmoCommand;

impl CommandDeclaration for GameWeaponAmmoCommand {
  const NAME: &'static str = "ammo";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "reloads the drawn firearm with the next ammo type it takes, as its key does";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponAmmoCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(
      line,
      WeaponCommand::NextAmmoType,
      "The weapon reloads with the next ammo type",
    )
  }
}
