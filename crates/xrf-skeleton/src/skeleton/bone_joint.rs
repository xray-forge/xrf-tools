use crate::skeleton::joint_limit::JointLimit;

/// Joint about which a bone turns against its parent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneJoint {
  /// Turns about the bone's own X, Y and Z axes from its bind pose.
  pub limits: [JointLimit; 3],
}
