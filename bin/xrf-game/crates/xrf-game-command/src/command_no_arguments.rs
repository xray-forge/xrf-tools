use serde::{Deserialize, Serialize};

use crate::command_argument::command_argument::CommandArgument;
use crate::command_arguments::CommandArguments;

/// Arguments of a command that takes none (`quit`, `saves`); any word after its name is refused.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandNoArguments {}

impl CommandArguments for CommandNoArguments {
  fn describe() -> Vec<CommandArgument> {
    Vec::new()
  }
}
