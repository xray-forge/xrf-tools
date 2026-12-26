use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon release`: releases the drawn firearm's trigger, as releasing its fire key does.
pub(crate) struct GameWeaponReleaseCommand;

impl CommandDeclaration for GameWeaponReleaseCommand {
  const NAME: &'static str = "release";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "releases the trigger, as releasing its key does";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponReleaseCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(line, WeaponCommand::Fire { is_down: false }, "The trigger is let go")
  }
}
