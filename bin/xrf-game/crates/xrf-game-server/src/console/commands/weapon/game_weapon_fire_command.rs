use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon fire`: pulls the drawn weapon's trigger, as its held fire key does, until `weapon release`.
pub(crate) struct GameWeaponFireCommand;

impl CommandDeclaration for GameWeaponFireCommand {
  const NAME: &'static str = "fire";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "holds the trigger of the drawn weapon, throws a grenade or strikes with a knife, as its key does, until \
     `weapon release`";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponFireCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(line, WeaponCommand::Fire { is_down: true }, "The trigger is pulled")
  }
}
