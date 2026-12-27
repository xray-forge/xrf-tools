use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::description::game_availability::GameAvailability;

/// Console command as its declaration states it: its name and arguments, the runs that hold it, the call that exposes
/// it to agents, and the schema of its typed answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConsoleCommandDescription {
  /// Full name that starts a line: a group with its verb (`camera pose`), or one word.
  pub name: String,
  /// Purpose of the command, as `help` lists it.
  pub about: String,
  /// Runs that hold the command: every run (`release`) or development runs only (`development`).
  pub availability: GameAvailability,
  /// Usage of the arguments, as `help` writes it after the name (`<x> <y> <z> [free]`); empty when there are none.
  pub usage: String,
  /// JSON Schema of the arguments: an object of them by name that lists the required ones and allows no other names.
  pub input: Value,
  /// Call that exposes the command to agents, with values instead of a console line (`pose`); `None` when the command
  /// is not exposed. The bridge offers it as the tool `game_<call>` (`game_pose`).
  pub exposure: Option<String>,
  /// JSON Schema of the typed value the command answers beside its lines; `None` when it declares none.
  pub answer: Option<Value>,
}
