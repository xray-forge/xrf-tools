use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::stack_policy::StackPolicy;

/// Rule for putting an effect on a creature that already has one of the same group. Only one effect of a group stays
/// on.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
pub struct EffectStacking {
  /// Name shared by the effects of one group. Without it, the effect is alone in its group.
  pub group: Option<String>,
  /// Action when the effect is put on while it is already on.
  #[field(default = "replace")]
  pub policy: StackPolicy,
  /// Greatest count of the effect under the `stack` policy. Without it, there is no limit.
  #[field(min = 1)]
  pub limit: Option<u16>,
}

impl Default for EffectStacking {
  /// Creates a group of the effect alone, where putting it on again replaces it.
  fn default() -> Self {
    Self {
      group: None,
      policy: StackPolicy::Replace,
      limit: None,
    }
  }
}
