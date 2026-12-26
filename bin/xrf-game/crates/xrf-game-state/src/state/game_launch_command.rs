use serde::{Deserialize, Serialize};

/// Launches creature `creature`, a raw id, as a jump or a blast does. At the next tick its velocity changes by
/// `forward` m/s along its facing (back if negative) and by `up` m/s.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameLaunchCommand {
  pub creature: u64,
  pub forward: f32,
  pub up: f32,
}
