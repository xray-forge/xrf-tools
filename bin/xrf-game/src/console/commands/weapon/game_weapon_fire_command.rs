use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `weapon fire`, a verb of the weapon group: pulls the drawn firearm's trigger as its fire key held down does, held
/// until `weapon release`, through the loop.
pub(crate) struct GameWeaponFireCommand;

impl CommandDeclaration for GameWeaponFireCommand {
  const NAME: &'static str = "fire";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "pulls the drawn firearm's trigger as its key does, held until weapon release";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeaponFireCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(state, WeaponCommand::Fire { is_down: true }, "The trigger is pulled")
  }
}
