use crate::motions::SkeletonMotionPayload;
use crate::parameters::SkeletonMotionDefinition;

/// One motion of a bank: how it plays and the keys it plays, which the two motion chunks store apart and pair by
/// ordinal, definition `n` with payload `n + 1`.
#[derive(Clone, Debug, PartialEq)]
pub struct SkeletonMotion {
  pub definition: SkeletonMotionDefinition,
  pub payload: SkeletonMotionPayload,
}

impl SkeletonMotion {
  /// The motion's name, which the engine looks it up by: the definition's, not the payload's leftover label.
  pub fn get_name(&self) -> &str {
    &self.definition.name
  }

  /// Whether the payload's preserved label no longer matches the name of the definition it pairs with.
  pub fn has_diverging_label(&self) -> bool {
    !self.payload.label.eq_ignore_ascii_case(&self.definition.name)
  }
}
