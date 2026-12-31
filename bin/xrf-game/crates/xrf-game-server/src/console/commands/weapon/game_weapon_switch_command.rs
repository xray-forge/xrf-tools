use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon switch`: switches the drawn weapon to its second attack and back, or makes one that strikes, as its key
/// does.
pub(crate) struct GameWeaponSwitchCommand;

impl CommandDeclaration for GameWeaponSwitchCommand {
  const NAME: &'static str = "switch";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "switches the drawn weapon to its second attack, as a grenade launcher, and back, or makes one that strikes, as \
     that of a bayonet";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponSwitchCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(line, WeaponCommand::SwitchAttack, "The weapon switches its attack")
  }
}
