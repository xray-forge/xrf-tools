use xrf_game_console::{ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};

use crate::console::commands::settings::game_bind_command::GameBindCommand;
use crate::console::commands::settings::game_settings_list_command::GameSettingsListCommand;
use crate::console::commands::settings::game_settings_save_command::GameSettingsSaveCommand;
use crate::console::game_console_family::GameConsoleFamily;
use crate::input::game_action::GameAction;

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
    registry.register(ConsoleCommand::of::<GameBindCommand>().with_argument(Self::create_action_argument()));
  }

  /// Creates `bind`'s action argument, listing every bindable action with what it does for `help bind` and
  /// completion, the list its supplied word is read from.
  fn create_action_argument() -> ConsoleArgument {
    ConsoleArgument::new(
      "action",
      GameAction::ALL.map(|action| ConsoleValue::new(action.get_name(), action.get_title())),
    )
  }
}
