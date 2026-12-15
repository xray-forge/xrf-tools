use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `menu` takes: whether to open the menu or close it, switched with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameMenuArguments {
  /// Open the menu on or close it off; switched with none
  pub(crate) switch: Option<bool>,
}
