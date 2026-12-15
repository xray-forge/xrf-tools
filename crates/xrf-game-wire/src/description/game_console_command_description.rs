use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One console command as its declaration states it: what a line names it by and takes, which builds hold it, the
/// bridge's tool calling it, and the typed value it answers beside its lines.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConsoleCommandDescription {
  /// Its whole name as a line starts with it: a group's verb after its group (`camera pose`), else one word.
  pub name: String,
  /// What it does, as `help` lists it.
  pub about: String,
  /// Which builds hold it: `shipping`, `cheat` or `development`.
  pub availability: String,
  /// Its arguments' usage after its name, as `help` writes it (`<x> <y> <z> [free]`); empty where it takes none.
  pub usage: String,
  /// Its arguments as JSON Schema: an object of them by name, the required ones listed, no other names taken.
  pub input: Value,
  /// The name of the bridge's tool calling it, where the bridge offers it as a tool of its own (`game_pose`).
  pub exposure: Option<String>,
  /// The JSON Schema of the typed value it answers beside its lines, where it declares one.
  pub answer: Option<Value>,
}
