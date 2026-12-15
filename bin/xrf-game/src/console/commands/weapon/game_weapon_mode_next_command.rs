use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `weapon mode_next`, a verb of the weapon group: turns the drawn firearm's fire mode forward, as its key does,
/// through the loop.
pub(crate) struct GameWeaponModeNextCommand;

impl CommandDeclaration for GameWeaponModeNextCommand {
  const NAME: &'static str = "mode_next";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "turns the fire mode forward, as its key does";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeaponModeNextCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(
      state,
      WeaponCommand::FireMode { is_next: true },
      "The fire mode turns forward",
    )
  }
}
