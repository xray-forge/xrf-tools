use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

use crate::console::context::game_console_pace::GameConsolePace;

/// What `step` takes: how many ticks to run before pausing.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameStepArguments {
  /// The ticks to run, one unless given
  #[argument(min = 1, max = GameConsolePace::MOST_TICKS)]
  pub(crate) ticks: Option<u64>,
}
