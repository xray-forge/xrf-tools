use serde::{Deserialize, Serialize};

/// Tells creature `attacker` to attack `target` with the firearm in its hands, by raw ids, or to stop attacking when
/// none: its controller aims and pulls the trigger from then on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameAttackCommand {
  pub attacker: u64,
  pub target: Option<u64>,
}
