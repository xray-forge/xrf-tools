use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon fire`, a verb of the weapon group: pulls the drawn firearm's trigger as its fire key held down does, held
/// until `weapon release`, through the loop.
pub(crate) struct GameWeaponFireCommand;

impl CommandDeclaration for GameWeaponFireCommand {
  const NAME: &'static str = "fire";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "pulls the drawn firearm's trigger as its key does, held until weapon release";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponFireCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(line, WeaponCommand::Fire { is_down: true }, "The trigger is pulled")
  }
}
