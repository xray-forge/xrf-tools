use xrf_game_command::CommandValues;
use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_script::GameActionCommand;
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::commands::action::game_action_signature::GameActionSignature;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Console commands that run an action of the world's rules by hand. They go through the loop, so they are recorded and
/// replayed.
pub(crate) struct GameActionCommands;

impl GameActionCommands {
  /// Registers a command for each action whose parameters a line can write.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    for action in GameActionSignature::list() {
      registry.register(ConsoleCommand::of_signature(
        action.get_signature().clone(),
        |line, values| Self::send(line, action, values),
      ));
    }
  }

  fn send(line: &mut GameServerLine<'_>, action: &GameActionSignature, values: &CommandValues) -> ConsoleReply {
    let name: &str = action.get_signature().name;
    let command: GameActionCommand = match action.create_command(values) {
      Ok(command) => command,
      Err(message) => return ConsoleReply::Now(ConsoleAnswer::fail(message)),
    };

    line.send(
      GameCommandKind::World(GameWorldCommand::RunAction(command)),
      &format!("Action {name} is done"),
    )
  }
}
