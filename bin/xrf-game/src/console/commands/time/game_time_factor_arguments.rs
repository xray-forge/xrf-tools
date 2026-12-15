use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `al_time_factor` takes: the factor to set, shown with none.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameTimeFactorArguments {
  /// Game seconds a second, above 0; shown with none
  #[argument(above = 0.0)]
  pub(crate) factor: Option<f32>,
}
