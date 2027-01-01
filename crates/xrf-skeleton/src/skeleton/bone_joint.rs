use crate::skeleton::joint_limit::JointLimit;

/// Joint about which a bone turns against its parent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneJoint {
  /// Turns about the bone's own X, Y and Z axes from its bind pose.
  pub limits: [JointLimit; 3],
}

impl BoneJoint {
  /// Joint that turns every way. A bone does not come apart from its parent, so this is also the joint of one that its
  /// format ties to no joint.
  pub const FREE: Self = Self {
    limits: [JointLimit::FREE; 3],
  };

  /// Creates the joint of a wheel, which steers about X within `steering` and spins about Z.
  pub fn new_wheel(steering: JointLimit) -> Self {
    Self {
      limits: [steering, JointLimit::LOCKED, JointLimit::FREE],
    }
  }

  /// Creates the joint of a slider that turns about Z within `turn`. A bone does not slide, so this is all it does.
  pub fn new_slider(turn: JointLimit) -> Self {
    Self {
      limits: [JointLimit::LOCKED, JointLimit::LOCKED, turn],
    }
  }
}
