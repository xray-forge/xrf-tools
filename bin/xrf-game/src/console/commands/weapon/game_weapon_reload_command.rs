use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `weapon reload`, a verb of the weapon group: reloads the drawn firearm, as its reload key does, through the loop.
pub(crate) struct GameWeaponReloadCommand;

impl CommandDeclaration for GameWeaponReloadCommand {
  const NAME: &'static str = "reload";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "reloads the drawn firearm, as its key does";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeaponReloadCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(state, WeaponCommand::Reload, "The weapon reloads")
  }
}
