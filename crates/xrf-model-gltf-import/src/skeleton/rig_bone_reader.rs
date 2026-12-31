use std::f32::consts::PI;

use xrf_model_definition::{JointLimit as RigLimit, RigBone, RigJoint, RigJointKind};
use xrf_skeleton::{Bone, BoneJoint, JointLimit};

use crate::game_space::GameSpace;

/// Reads what a rig tells of a bone and its glTF file does not.
pub(crate) struct RigBoneReader;

impl RigBoneReader {
  /// Limit of an axis that nothing holds.
  const FREE: JointLimit = JointLimit {
    minimum: -PI,
    maximum: PI,
  };

  /// Gives `bone` the surface, the mass and the joint of `rig`.
  pub(crate) fn read(rig: &RigBone, bone: &mut Bone) {
    bone.surface = rig.surface.clone().unwrap_or_default();
    bone.mass = rig.mass;
    bone.ignores_rays = rig.ignores_rays;
    bone.ignores_physics = rig.ignores_physics;
    bone.joint = Self::read_joint(&rig.joint);
  }

  /// Reads the turns of a joint, `None` for a bone that does not move. The bones of the game do not slide, so a slider
  /// only turns, and they do not come apart, so a free one turns every way.
  fn read_joint(joint: &RigJoint) -> Option<BoneJoint> {
    let [x, y, z] = GameSpace::mirror_limits(joint.angular_limits.map(|it| it.map(Self::convert_to_radians)))
      .map(Option::unwrap_or_default);
    let held: JointLimit = JointLimit::default();

    Some(BoneJoint {
      limits: match joint.kind {
        RigJointKind::Rigid => return None,
        RigJointKind::Ball => [x, y, z],
        RigJointKind::Wheel => [x, held, Self::FREE],
        RigJointKind::Slider => [held, held, z],
        RigJointKind::Free => [Self::FREE; 3],
      },
    })
  }

  fn convert_to_radians(limit: RigLimit) -> JointLimit {
    JointLimit {
      minimum: limit.minimum.to_radians(),
      maximum: limit.maximum.to_radians(),
    }
  }
}
