use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::weapon::game_weapon_read::GameWeaponRead;

/// `weapon`, the weapon group's own command: shows the player's drawn firearm as it stands between two ticks.
pub(crate) struct GameWeaponCommand;

impl CommandDeclaration for GameWeaponCommand {
  const NAME: &'static str = GameWeaponCommands::WEAPON;
  const ABOUT: &'static str =
    "shows the player's drawn firearm: its state and motion, rounds loaded and carried, ammo and fire mode";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.ask(GameWeaponRead)
  }
}
