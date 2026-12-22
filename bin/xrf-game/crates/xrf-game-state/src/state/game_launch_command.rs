use serde::{Deserialize, Serialize};

/// Launches creature `creature`, by raw id, along where it faces: its velocity changes by `forward` metres a second
/// ahead, or back below 0, and by `up` at the next tick, as a jump or a blast throws it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameLaunchCommand {
  pub creature: u64,
  pub forward: f32,
  pub up: f32,
}
