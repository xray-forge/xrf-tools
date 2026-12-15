use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `weapon release`, a verb of the weapon group: lets the drawn firearm's trigger go, as its fire key let up does,
/// through the loop.
pub(crate) struct GameWeaponReleaseCommand;

impl CommandDeclaration for GameWeaponReleaseCommand {
  const NAME: &'static str = "release";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "lets the trigger go, as its key let up does";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeaponReleaseCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(state, WeaponCommand::Fire { is_down: false }, "The trigger is let go")
  }
}
