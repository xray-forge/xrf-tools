use serde::{Deserialize, Serialize};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_wire::{CommandArguments, CommandAvailability, CommandDeclaration};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::run::game_flow_stage::GameFlowStage;

/// `menu [on|off]`: over a game played holds or releases it under the menu's own reason, as Escape does; with no game
/// the menu shows already and cannot close; while a game loads it refuses, as the load's view covers the window.
/// Shipping, as Escape and the menu's Resume run it.
pub(crate) struct GameMenuCommand;

impl CommandDeclaration for GameMenuCommand {
  const NAME: &'static str = "menu";
  const ABOUT: &'static str = "opens the menu over the game played, holding it paused, or closes it; switches with \
    none, as Escape does. With no game the menu always shows";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = GameMenuArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameMenuCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameMenuArguments) -> ConsoleReply {
    let switch: Option<GameConsoleSwitch> = arguments.switch.map(GameConsoleSwitch::of);

    match state.flow {
      GameFlowStage::Playing => state.with_pace(|pace| pace.menu(switch)),
      GameFlowStage::Loading => ConsoleReply::Now(ConsoleAnswer::fail(
        "A game loads: the menu opens over it once it plays, and 'stop' ends the load",
      )),
      GameFlowStage::Menu if switch == Some(GameConsoleSwitch::Off) => ConsoleReply::Now(ConsoleAnswer::fail(
        "No game runs: the menu shows until one starts, as with 'start <spawn>'",
      )),
      GameFlowStage::Menu => ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from(
        "The menu shows: no game runs",
      )])),
    }
  }
}

/// What `menu` takes: whether to open the menu or close it, switched with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameMenuArguments {
  /// Open the menu on or close it off; switched with none
  pub(crate) switch: Option<bool>,
}
