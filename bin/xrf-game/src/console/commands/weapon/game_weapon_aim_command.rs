use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `weapon aim`, a verb of the weapon group: raises the drawn firearm's sights as its aim key held down does, held
/// until `weapon lower`, through the loop.
pub(crate) struct GameWeaponAimCommand;

impl CommandDeclaration for GameWeaponAimCommand {
  const NAME: &'static str = "aim";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "raises the sights as its key does, held until weapon lower";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameWeaponAimCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(state, WeaponCommand::Aim { is_down: true }, "The sights are raised")
  }
}
