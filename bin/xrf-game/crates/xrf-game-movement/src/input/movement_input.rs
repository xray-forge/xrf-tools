use std::time::Duration;

use serde::{Deserialize, Serialize};
use xrf_game_contract::MovementInputKind;

/// Player input with its time on the platform event clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovementInput {
  #[serde(with = "xrf_units::duration_ms")]
  pub at: Duration,
  pub kind: MovementInputKind,
}
