use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::weapon::game_weapon_read::GameWeaponRead;

/// `weapon`, the weapon group's own command: shows the player's drawn firearm as it stands between two ticks.
pub(crate) struct GameWeaponCommand;

impl CommandDeclaration for GameWeaponCommand {
  const NAME: &'static str = GameWeaponCommands::WEAPON;
  const ABOUT: &'static str =
    "shows the player's drawn firearm: its state and motion, rounds loaded and carried, ammo and fire mode";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeaponCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.ask(GameWeaponRead)
  }
}
