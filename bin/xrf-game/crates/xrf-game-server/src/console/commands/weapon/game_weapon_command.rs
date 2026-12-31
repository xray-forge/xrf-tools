use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::weapon::game_weapon_read::GameWeaponRead;

/// `weapon`: shows the player's drawn weapon.
pub(crate) struct GameWeaponCommand;

impl CommandDeclaration for GameWeaponCommand {
  const NAME: &'static str = GameWeaponCommands::WEAPON;
  const ABOUT: &'static str = "shows the player's drawn weapon: its state and motion, its rounds, ammo and fire mode, or how it is \
    thrown or strikes, and each value of its next shot or strike with what makes it so";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.ask(GameWeaponRead)
  }
}
