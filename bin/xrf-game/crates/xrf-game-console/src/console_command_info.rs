use serde_json::Value;
use xrf_game_command::CommandSignature;

/// A command a console line runs, as declared, for an account of the console beyond its lines, as the game's
/// description gives it: its signature and the schema of the typed value it answers beside its lines. Godot's
/// `MethodInfo` is its peer.
#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleCommandInfo {
  /// Its declaration's signature, which its help, its line's words and its schema are read from.
  pub signature: CommandSignature,
  /// The schema of the typed value it answers beside its lines (`CommandAnswer::create_schema`); none for a command
  /// answering lines alone.
  pub answer: Option<Value>,
}
