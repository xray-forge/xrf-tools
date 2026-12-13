use xrf_game_console::{ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::input::game_action::GameAction;

/// Console commands over the settings store: saving changes, key bindings and mouse sensitivity by X-Ray names.
pub(crate) struct GameSettingsCommands;

impl GameSettingsCommands {
  /// Line saving changed settings, X-Ray's `cfg_save`; `save` saves the game.
  pub(crate) const SAVE: &'static str = "cfg_save";

  /// Registers settings commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::SAVE,
      "",
      "saves the settings changed here to the settings file",
      |state: &mut GameConsoleState<'_>, _| state.save(),
    ));
    // The key is left undeclared: SDL names some 250 keys, too many for help to list or completion to offer.
    registry.register(
      ConsoleCommand::new(
        "bind",
        "<action> [key|none]",
        "binds an action to a key in place of the tree's, a key by SDL's name or X-Ray's, none to restore the tree's; \
         with no key shows the action's",
        |state: &mut GameConsoleState<'_>, argument| state.bind(GameConsoleState::BINDINGS, argument),
      )
      .with_argument(Self::create_action_argument()),
    );
    registry.register(
      ConsoleCommand::new(
        "bind_sec",
        "<action> [key|none]",
        "binds an action's second key, as bind does its main one",
        |state: &mut GameConsoleState<'_>, argument| state.bind(GameConsoleState::BINDINGS_SECONDARY, argument),
      )
      .with_argument(Self::create_action_argument()),
    );
    registry.register(ConsoleCommand::new(
      "sensitivity",
      "<radians a count>",
      "shows or sets how far a count of the mouse turns the view, in X-Ray's mouse_sens place",
      |state: &mut GameConsoleState<'_>, argument| state.set_or_show(GameConsoleState::SENSITIVITY, argument),
    ));
  }

  /// Creates the action argument of `bind` and `bind_sec`, listing every bindable action.
  fn create_action_argument() -> ConsoleArgument {
    ConsoleArgument::new(
      "action",
      GameAction::ALL.map(|action| ConsoleValue::new(action.get_name(), action.get_title())),
    )
  }
}
