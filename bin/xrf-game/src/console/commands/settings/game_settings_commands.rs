use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::settings::game_bind_command::GameBindCommand;
use crate::console::commands::settings::game_settings_list_command::GameSettingsListCommand;
use crate::console::commands::settings::game_settings_save_command::GameSettingsSaveCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands over the settings store: listing and saving the settings, and key bindings. A setting itself is
/// shown and set by its dotted path, as `input.sensitivity 0.004`.
pub(crate) struct GameSettingsCommands;

impl GameSettingsCommands {
  /// The settings group's name: its verbs list and save them.
  pub(crate) const SETTINGS: &'static str = "settings";

  /// Registers settings commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameSettingsListCommand>());
    registry.register(ConsoleCommand::of::<GameSettingsSaveCommand>());
    registry.register(ConsoleCommand::of::<GameBindCommand>());
  }
}
