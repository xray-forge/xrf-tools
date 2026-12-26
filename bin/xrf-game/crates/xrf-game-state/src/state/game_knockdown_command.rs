use serde::{Deserialize, Serialize};

/// Knocks down creature `creature`, a raw id, as a blow does. At the next tick its body falls limp, thrown at `forward`
/// m/s along its facing (back if negative) and `up` m/s.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameKnockdownCommand {
  pub creature: u64,
  pub forward: f32,
  pub up: f32,
}
