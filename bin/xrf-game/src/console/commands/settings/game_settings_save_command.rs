use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::settings::game_settings_commands::GameSettingsCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `settings save`, X-Ray's `cfg_save`: saves the settings changed since the last save to the settings file. Shipping,
/// as the tools' menu bar runs it.
pub(crate) struct GameSettingsSaveCommand;

impl CommandDeclaration for GameSettingsSaveCommand {
  const NAME: &'static str = "save";
  const GROUP: Option<&'static str> = Some(GameSettingsCommands::SETTINGS);
  const ABOUT: &'static str = "saves the settings changed here to the settings file";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameSettingsSaveCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(state.save())
  }
}
