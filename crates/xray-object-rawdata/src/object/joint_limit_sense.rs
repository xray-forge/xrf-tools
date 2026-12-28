use xray_skeleton::SkeletonJointLimit;

/// Conversion of joint limits between the editor and the physics engine, which turn a joint in opposite senses.
pub(crate) struct JointLimitSense;

impl JointLimitSense {
  /// Returns the limit in the other sense.
  ///
  /// `SJointIKData::Export` stores the authored `(min, max)` as `(-max, -min)`, and the same flip turns it back.
  pub(crate) fn flip(limit: SkeletonJointLimit) -> SkeletonJointLimit {
    SkeletonJointLimit {
      min: -limit.max,
      max: -limit.min,
      ..limit
    }
  }
}
