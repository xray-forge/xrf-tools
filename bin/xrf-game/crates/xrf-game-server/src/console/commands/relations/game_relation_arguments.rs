use serde::{Deserialize, Serialize};
use xrf_game_command::CommandArguments;

/// Arguments of `relations faction` and `relations species`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameRelationArguments {
  /// Name of the one whose relations to show
  pub(crate) name: String,
  /// Name of another of its kind, to show the two alone and the line that decides each way; every one by default
  pub(crate) other: Option<String>,
}
