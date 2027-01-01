use xrf_model_definition::{JointLimit as RigLimit, RigBone, RigJoint, RigJointKind};
use xrf_skeleton::{Bone, BoneJoint, JointLimit};

use crate::game_space::GameSpace;

/// Reads what a rig tells of a bone and its glTF file does not.
pub(crate) struct RigBoneReader;

impl RigBoneReader {
  /// Gives `bone` the surface, the mass and the joint of `rig`.
  pub(crate) fn read(rig: &RigBone, bone: &mut Bone) {
    bone.surface = rig.surface.clone().unwrap_or_default();
    bone.mass = rig.mass;
    bone.ignores_rays = rig.ignores_rays;
    bone.ignores_physics = rig.ignores_physics;
    bone.joint = Self::read_joint(&rig.joint);
  }

  /// Reads the turns of a joint, `None` for a bone that does not move.
  fn read_joint(joint: &RigJoint) -> Option<BoneJoint> {
    let [x, y, z] = GameSpace::mirror_limits(joint.angular_limits.map(|it| it.map(Self::convert_to_radians)))
      .map(Option::unwrap_or_default);

    match joint.kind {
      RigJointKind::Rigid => None,
      RigJointKind::Ball => Some(BoneJoint { limits: [x, y, z] }),
      RigJointKind::Wheel => Some(BoneJoint::new_wheel(x)),
      RigJointKind::Slider => Some(BoneJoint::new_slider(z)),
      RigJointKind::Free => Some(BoneJoint::FREE),
    }
  }

  fn convert_to_radians(limit: RigLimit) -> JointLimit {
    JointLimit {
      minimum: limit.minimum.to_radians(),
      maximum: limit.maximum.to_radians(),
    }
  }
}
