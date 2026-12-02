use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::game_status_read::GameStatusRead;
use crate::read::hooks::game_hooks_read::GameHooksRead;

/// Console commands for play as a whole: quitting, status and hook points.
pub(crate) struct GamePlayCommands;

impl GamePlayCommands {
  /// Line quitting the game.
  pub(crate) const QUIT: &'static str = "quit";

  /// Registers play commands.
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
