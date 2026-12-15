use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::description::game_console_command_availability::GameConsoleCommandAvailability;

/// One console command as its declaration states it: what a line names it by and takes, which runs hold it, the
/// remote call agents reach it by, and the typed value it answers beside its lines.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConsoleCommandDescription {
  /// Its whole name as a line starts with it: a group's verb after its group (`camera pose`), else one word.
  pub name: String,
  /// What it does, as `help` lists it.
  pub about: String,
  /// Which runs hold it: every run (`release`) or development runs only (`development`).
  pub availability: GameConsoleCommandAvailability,
  /// Its arguments' usage after its name, as `help` writes it (`<x> <y> <z> [free]`); empty where it takes none.
  pub usage: String,
  /// Its arguments as JSON Schema: an object of them by name, the required ones listed, no other names taken.
  pub input: Value,
  /// The exposed call agents reach it by with values, no console line between, where its declaration exposes it
  /// (`pose`); the bridge offers it as its tool `game_<call>` (`game_pose`).
  pub exposure: Option<String>,
  /// The JSON Schema of the typed value it answers beside its lines, where it declares one.
  pub answer: Option<Value>,
}
