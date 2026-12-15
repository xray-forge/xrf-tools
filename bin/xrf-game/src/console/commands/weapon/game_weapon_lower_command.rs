use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `weapon lower`, a verb of the weapon group: lowers the drawn firearm's sights, as its aim key let up does, through
/// the loop.
pub(crate) struct GameWeaponLowerCommand;

impl CommandDeclaration for GameWeaponLowerCommand {
  const NAME: &'static str = "lower";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "lowers the sights, as the aim key let up does";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeaponLowerCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(state, WeaponCommand::Aim { is_down: false }, "The sights are lowered")
  }
}
