use crate::motions::SkeletonMotionPayload;
use crate::parameters::SkeletonMotionDefinition;

/// Motion of a bank. The two motion chunks store its definition and its keys apart, definition `n` with payload child
/// `n + 1`.
#[derive(Clone, Debug, PartialEq)]
pub struct SkeletonMotion {
  pub definition: SkeletonMotionDefinition,
  pub payload: SkeletonMotionPayload,
}

impl SkeletonMotion {
  /// Returns the definition's name, which the engine looks the motion up by.
  pub fn get_name(&self) -> &str {
    &self.definition.name
  }

  /// Returns whether the payload label differs from the motion's name, ignoring ASCII case.
  pub fn has_diverging_label(&self) -> bool {
    !self.payload.label.eq_ignore_ascii_case(&self.definition.name)
  }
}
