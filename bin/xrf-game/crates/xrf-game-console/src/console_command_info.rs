use serde_json::Value;
use xrf_game_command::CommandSignature;

/// Description of a declared console command, for the game's description of its console.
#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleCommandInfo {
  /// Declared signature.
  pub signature: CommandSignature,
  /// Schema of the typed answer (`CommandAnswer::create_schema`); `None` for a command that answers only lines.
  pub answer: Option<Value>,
}
