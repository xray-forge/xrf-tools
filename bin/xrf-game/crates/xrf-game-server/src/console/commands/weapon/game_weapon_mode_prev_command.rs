use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::WeaponCommand;

use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `weapon mode_prev`, a verb of the weapon group: turns the drawn firearm's fire mode back, as its key does, through
/// the loop.
pub(crate) struct GameWeaponModePrevCommand;

impl CommandDeclaration for GameWeaponModePrevCommand {
  const NAME: &'static str = "mode_prev";
  const GROUP: Option<&'static str> = Some(GameWeaponCommands::WEAPON);
  const ABOUT: &'static str = "turns the fire mode back, as its key does";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameWeaponModePrevCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    GameWeaponCommands::send(
      line,
      WeaponCommand::FireMode { is_next: false },
      "The fire mode turns back",
    )
  }
}
