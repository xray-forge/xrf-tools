use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `game_time` takes: the time of day to move forward to, shown with none.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameTimeOfDayArguments {
  /// The time of day to move forward to, hh:mm; shown with none
  #[argument(usage = "[hh:mm]")]
  pub(crate) time: Option<String>,
}
