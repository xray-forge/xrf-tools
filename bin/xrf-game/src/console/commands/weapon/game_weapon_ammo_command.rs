use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `weapon ammo`, a verb of the weapon group: reloads the drawn firearm with the next ammo type it takes, as its ammo
/// key does, through the loop.
pub(crate) struct GameWeaponAmmoCommand;

impl CommandDeclaration for GameWeaponAmmoCommand {
  const NAME: &'static str = "ammo";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "reloads the drawn firearm with the next ammo type it takes, as its key does";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeaponAmmoCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(
      state,
      WeaponCommand::NextAmmoType,
      "The weapon reloads with the next ammo type",
    )
  }
}
