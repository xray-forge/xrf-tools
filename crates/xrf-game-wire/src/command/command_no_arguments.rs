use serde::{Deserialize, Serialize};

use crate::command::command_argument::command_argument::CommandArgument;
use crate::command::command_arguments::CommandArguments;

/// The arguments of a command that takes none (`quit`, `saves`): its values are an empty object, its line its name
/// alone, and a word after the name is refused as past what it takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandNoArguments {}

impl CommandArguments for CommandNoArguments {
  fn describe() -> Vec<CommandArgument> {
    Vec::new()
  }
}
