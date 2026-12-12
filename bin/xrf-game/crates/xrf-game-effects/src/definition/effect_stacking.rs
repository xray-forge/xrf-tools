use crate::definition::stack_policy::StackPolicy;

/// Which effects stand in for each other on a creature, Unreal's stacking by target and Baldur's Gate 3's `StackId`:
/// one active effect a group, applied by `policy`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectStacking {
  pub group: String,
  pub policy: StackPolicy,
}
