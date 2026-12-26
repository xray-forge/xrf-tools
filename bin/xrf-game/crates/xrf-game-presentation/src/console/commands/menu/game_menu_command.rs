use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_server::GameFlowStage;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Arguments of `menu`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameMenuArguments {
  /// Open the menu on or close it off; switched with none
  pub(crate) switch: Option<bool>,
}

/// `menu [on|off]`: opens or closes the main menu over a game, pausing or resuming it, as Escape does.
///
/// Without a game the menu already shows and cannot close. While a game loads the command is refused, since the loading
/// view covers the window. Release runs have it too.
pub(crate) struct GameMenuCommand;

impl CommandDeclaration for GameMenuCommand {
  const NAME: &'static str = "menu";
  const ABOUT: &'static str = "opens the menu over the game played, holding it paused, or closes it; switches with \
    none, as Escape does. With no game the menu always shows";

  type Availability = Release;
  type Arguments = GameMenuArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameMenuCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameMenuArguments) -> ConsoleReply {
    match state.flow {
      GameFlowStage::Playing => state.server.with_pace(|pace| pace.menu(arguments.switch)),
      GameFlowStage::Loading => ConsoleReply::Now(ConsoleAnswer::fail(
        "A game loads: the menu opens over it once it plays, and 'stop' ends the load",
      )),
      GameFlowStage::Menu if arguments.switch == Some(false) => ConsoleReply::Now(ConsoleAnswer::fail(
        "No game runs: the menu shows until one starts, as with 'start <spawn>'",
      )),
      GameFlowStage::Menu => ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from(
        "The menu shows: no game runs",
      )])),
    }
  }
}
