use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::stack_policy::StackPolicy;

/// What putting an effect on does where one of its group is on the creature already: only one of a group stays on.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
pub struct EffectStacking {
  /// The name effects of one group share; without it an effect stands in for itself alone.
  pub group: Option<String>,
  /// What putting it on does where it is on already.
  #[field(default = "replace")]
  pub policy: StackPolicy,
  /// Most times it counts under the `stack` policy; without it there is no limit.
  #[field(min = 1)]
  pub limit: Option<u16>,
}

impl Default for EffectStacking {
  /// Stands in for itself alone, put on anew.
  fn default() -> Self {
    Self {
      group: None,
      policy: StackPolicy::Replace,
      limit: None,
    }
  }
}
