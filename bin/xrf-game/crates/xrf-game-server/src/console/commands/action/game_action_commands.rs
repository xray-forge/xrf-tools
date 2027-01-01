use serde_json::Value;
use xrf_game_command::{CommandSignature, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_script::GameActionCommand;
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::commands::action::game_action_signature::GameActionSignature;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Console commands that run an action of the world's rules by hand. They go through the loop, so they are recorded and
/// replayed.
pub struct GameActionCommands;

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

  /// Creates the line that runs the action `name` with `values`, an object of each under its argument's name.
  ///
  /// # Errors
  ///
  /// Returns the reason that no line runs it: no action has the name, or its command does not take the values.
  pub fn create_line(name: &str, values: &Value) -> Result<String, String> {
    let signature: &CommandSignature = GameActionSignature::list()
      .iter()
      .map(GameActionSignature::get_signature)
      .find(|signature| signature.name == name)
      .ok_or_else(|| format!("no action is named '{name}'"))?;

    CommandValues::read_json(signature, values)
      .map(|values| values.create_line(signature))
      .map_err(|error| error.to_string())
  }

  fn send(line: &mut GameServerLine<'_>, action: &GameActionSignature, values: &CommandValues) -> ConsoleReply {
    let name: &str = action.get_signature().name;
    let command: GameActionCommand = match action.create_command(values) {
      Ok(command) => command,
      Err(message) => return ConsoleReply::Now(ConsoleAnswer::fail(message)),
    };

    line.send_taken(
      GameCommandKind::World(GameWorldCommand::RunAction(command)),
      move |tick| {
        let outcome: &str = if tick.is_some() { "done" } else { "sent" };

        ConsoleAnswer::succeed(vec![format!("Action {name} is {outcome}")])
      },
    )
  }
}
