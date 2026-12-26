use xrf_game_command::{CommandDeclaration, CommandNoArguments, Release};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::settings::game_settings_commands::GameSettingsCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `settings save`, X-Ray's `cfg_save`: writes the settings changed since the last save to the settings file.
///
/// Release runs have it too, since the tools' menu bar runs it.
pub struct GameSettingsSaveCommand;

impl CommandDeclaration for GameSettingsSaveCommand {
  const NAME: &'static str = "save";
  const GROUP: Option<&'static str> = Some(GameSettingsCommands::SETTINGS);
  const ABOUT: &'static str = "saves the settings changed in this run to the settings file";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameSettingsSaveCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(state.save())
  }
}
