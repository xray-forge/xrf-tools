use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `save` takes: the name to save as, the rest of the line, the next quick save with none.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameSaveArguments {
  /// The name to save as, spaces and all; the next of three quick saves with none
  #[argument(rest)]
  pub(crate) name: Option<String>,
}
