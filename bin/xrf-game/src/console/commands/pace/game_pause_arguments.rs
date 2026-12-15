use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `pause` takes: whether to hold the game or run it, switched with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GamePauseArguments {
  /// Hold the game's ticks on or run them off; switched with none
  pub(crate) switch: Option<bool>,
}
