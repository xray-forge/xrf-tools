use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::command_argument::command_argument::CommandArgument;

/// Type a command's values are read into, one field per argument.
///
/// `#[derive(CommandArguments)]` lists the same fields serde reads and writes, so arguments are declared once.
pub trait CommandArguments: Serialize + DeserializeOwned {
  /// Lists the arguments in field order.
  fn describe() -> Vec<CommandArgument>;
}
