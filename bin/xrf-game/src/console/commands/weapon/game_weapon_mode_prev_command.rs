use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `weapon mode_prev`, a verb of the weapon group: turns the drawn firearm's fire mode back, as its key does, through
/// the loop.
pub(crate) struct GameWeaponModePrevCommand;

impl CommandDeclaration for GameWeaponModePrevCommand {
  const NAME: &'static str = "mode_prev";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "turns the fire mode back, as its key does";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeaponModePrevCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(
      state,
      WeaponCommand::FireMode { is_next: false },
      "The fire mode turns back",
    )
  }
}
