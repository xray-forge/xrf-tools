use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `saves delete` takes: the save to delete, the rest of the line.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameSavesDeleteArguments {
  /// The save to delete, spaces and all
  #[argument(rest)]
  pub(crate) name: String,
}
