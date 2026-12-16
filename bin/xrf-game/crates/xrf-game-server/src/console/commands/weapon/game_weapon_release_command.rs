use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon release`, a verb of the weapon group: lets the drawn firearm's trigger go, as its fire key let up does,
/// through the loop.
pub(crate) struct GameWeaponReleaseCommand;

impl CommandDeclaration for GameWeaponReleaseCommand {
  const NAME: &'static str = "release";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "lets the trigger go, as its key let up does";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponReleaseCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(line, WeaponCommand::Fire { is_down: false }, "The trigger is let go")
  }
}
