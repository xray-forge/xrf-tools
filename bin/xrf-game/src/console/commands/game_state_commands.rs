use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::archive::game_state_check_read::GameStateCheckRead;

/// Console commands checking the game's state as saves will hold it.
pub(crate) struct GameStateCommands;

impl GameStateCommands {
  /// State check command.
  pub(crate) const STATE_CHECK: &'static str = "state_check";

  /// Registers state commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::STATE_CHECK,
      "",
      "copies the world as a save's snapshot would and writes each archived part as a save, reading it back strictly: \
       the copy's cost, each part's bytes and costs, and whether it came back the same",
      |state: &mut GameConsoleState<'_>, _argument: Option<&str>| state.ask(GameStateCheckRead),
    ));
  }
}
