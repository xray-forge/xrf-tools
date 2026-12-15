use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::commands::play::game_menu_command::GameMenuCommand;
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::play::game_start_command::GameStartCommand;
use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::game_status_read::GameStatusRead;
use crate::read::hooks::game_hooks_read::GameHooksRead;
use crate::run::game_flow_stage::GameFlowStage;

/// Console commands for play as a whole: starting a game from a spawn and stopping it, as X-Ray's `start` and
/// `disconnect`, the menu, quitting, status and hook points.
pub(crate) struct GamePlayCommands;

impl GamePlayCommands {
  /// Command moving the game played to another level, as X-Ray's `jump_to_level`.
  pub(crate) const JUMP_TO_LEVEL: &'static str = "jump_to_level";

  /// Registers play commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameMenuCommand>());
    registry.register(ConsoleCommand::of::<GameStartCommand>());
    registry.register(ConsoleCommand::new(
      Self::JUMP_TO_LEVEL,
      "<level>",
      "moves the game played to a level of its game graph, holding it while the level loads; the actor arrives where \
       X-Ray's jump_to_level puts it, on the level's vertex nearest along the graph from where it stands",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::jump_to_level(state, argument.unwrap_or_default())
      },
    ));
    registry.register(ConsoleCommand::of::<GameStopCommand>());
    registry.register(ConsoleCommand::of::<GameQuitCommand>());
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

  /// Asks play to move the game played to the level `line` names, ignoring case. Refuses with no game played, one
  /// that replays a recording (which enters its own levels), or a name that is none of the game graph's levels.
  fn jump_to_level(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleAnswer {
    let named: &str = line.trim();

    if state.flow != GameFlowStage::Playing {
      return ConsoleAnswer::fail("No game is played: jump_to_level moves a game once it plays");
    }

    if state.game.as_ref().is_some_and(|game| game.game_loop.is_replaying()) {
      return ConsoleAnswer::fail("The game replays a recording, which enters its own levels");
    }

    let Some(level) = state.levels.iter().find(|level| level.eq_ignore_ascii_case(named)) else {
      return ConsoleAnswer::fail(format!(
        "No level was entered: the game graph has no level '{named}'; it has {}",
        state.levels.join(", ")
      ));
    };
    let level: String = level.clone();

    state
      .effects
      .push(GameConsoleEffect::JumpToLevel { level: level.clone() });

    ConsoleAnswer::succeed(vec![format!("Moving to level '{level}'")])
  }
}
