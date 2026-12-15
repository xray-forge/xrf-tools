use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `start` takes: the spawn to start from and the seed of its random draws.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameStartArguments {
  /// A spawn of the tree's spawns directory, by its name
  #[argument(supplied = "spawns")]
  pub(crate) spawn: String,
  /// The seed every random draw is keyed by; from the clock unless given
  pub(crate) seed: Option<u64>,
}
