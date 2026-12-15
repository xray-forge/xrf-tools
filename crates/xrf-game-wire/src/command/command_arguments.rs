use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::command::command_argument::command_argument::CommandArgument;

/// The type a command's values read into, one field an argument: derived (`#[derive(CommandArguments)]`), so the
/// arguments its signature lists are the fields serde reads and writes, declared once.
pub trait CommandArguments: Serialize + DeserializeOwned {
  /// Its arguments in their fields' order.
  fn describe() -> Vec<CommandArgument>;
}
