use serde::{Deserialize, Serialize};

/// Knocks creature `creature`, by raw id, down as a blow does: its body falls limp, thrown at the next tick by
/// `forward` metres a second along where it faces, or back below 0, and by `up`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameKnockdownCommand {
  pub creature: u64,
  pub forward: f32,
  pub up: f32,
}
