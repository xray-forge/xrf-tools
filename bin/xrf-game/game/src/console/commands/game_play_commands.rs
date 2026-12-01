use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::game_status_read::GameStatusRead;
use crate::read::hooks::game_hooks_read::GameHooksRead;

/// The console's commands for play as a whole: quitting, where the game stands, and the hook points its systems act
/// through.
pub(crate) struct GamePlayCommands;

impl GamePlayCommands {
  /// The line, a command alone, that quits the game.
  pub(crate) const QUIT: &'static str = "quit";

  /// Puts play's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::QUIT,
      "",
      "quits the game",
      |state: &mut GameConsoleState<'_>, _| {
        state.effects.push(GameConsoleEffect::Quit);

        ConsoleAnswer::succeed(vec![String::from("Quitting")])
      },
    ));
    registry.register(ConsoleCommand::new(
      "status",
      "",
      "where the game stands: its tick and day, the camera, the objects",
      |state: &mut GameConsoleState<'_>, _| state.ask(GameStatusRead),
    ));
    registry.register(ConsoleCommand::new(
      "hooks",
      "",
      "every hook point the game registered, in name order, with its kind (event, guard, modifier, condition, effect) \
       and whether it holds its default or was replaced",
      |state: &mut GameConsoleState<'_>, _| state.ask(GameHooksRead),
    ));
  }
}
