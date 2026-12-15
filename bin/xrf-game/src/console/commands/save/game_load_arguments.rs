use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `load` takes: the save to load, the rest of the line, the last written with none.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLoadArguments {
  /// The save to load, spaces and all; the last save written with none
  #[argument(rest)]
  pub(crate) name: Option<String>,
}
