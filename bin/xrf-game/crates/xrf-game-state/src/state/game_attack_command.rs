use serde::{Deserialize, Serialize};

/// Orders creature `attacker` to attack `target`, both raw ids, with the firearm in its hands; without a target, it
/// stops attacking.
///
/// From then on its controller aims and pulls the trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameAttackCommand {
  pub attacker: u64,
  pub target: Option<u64>,
}
