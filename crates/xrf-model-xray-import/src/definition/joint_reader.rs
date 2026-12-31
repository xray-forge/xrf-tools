use std::f32::consts::TAU;

use xray_ogf::OgfJointIkData;
use xray_skeleton::{SkeletonJointKind, SkeletonJointLimit};
use xrf_model_definition::{JointLimit, RigJoint, RigJointKind};

/// Reads the joint of a bone out of X-Ray's space.
pub(crate) struct JointReader;

impl JointReader {
  /// Bit of `ik_flags` for a joint that breaks, `SJointIKData::flBreakable`.
  const BREAKABLE_FLAG: u32 = 1 << 0;
  const FREE: JointLimit = JointLimit {
    minimum: -180.0,
    maximum: 180.0,
  };
  /// Largest angle in radians by which a range may fall short of a whole turn that it stands for.
  const TURN_TOLERANCE: f32 = 1e-3;

  /// Reads a joint. It is `None` for a record of no kind the engine knows, or with a limit that is no number.
  pub(crate) fn read(joint: &OgfJointIkData) -> Option<RigJoint> {
    if !joint.limits.iter().all(|it| it.min.is_finite() && it.max.is_finite()) {
      return None;
    }

    let [x, y, z]: &[SkeletonJointLimit; 3] = &joint.limits;
    let mut read: RigJoint = match joint.kind {
      // Its limits are what an editor left there.
      SkeletonJointKind::Rigid => RigJoint::default(),
      SkeletonJointKind::Joint => RigJoint {
        kind: RigJointKind::Ball,
        angular_limits: [Self::read_kept(x), Self::read_mirrored(y), Self::read_mirrored(z)],
        ..RigJoint::default()
      },
      SkeletonJointKind::Cloth => RigJoint {
        kind: RigJointKind::Ball,
        angular_limits: [Some(Self::FREE); 3],
        ..RigJoint::default()
      },
      SkeletonJointKind::Wheel => RigJoint {
        kind: RigJointKind::Wheel,
        angular_limits: [Self::read_kept(x), None, None],
        ..RigJoint::default()
      },
      SkeletonJointKind::Slider => RigJoint {
        kind: RigJointKind::Slider,
        angular_limits: [None, None, Self::read_mirrored(y)],
        linear_limit_z: Self::read_slide(x),
        ..RigJoint::default()
      },
      SkeletonJointKind::None => RigJoint {
        kind: RigJointKind::Free,
        ..RigJoint::default()
      },
      SkeletonJointKind::Unknown(_) => return None,
    };

    // Rigid joints do not turn, and hold whatever was in memory here.
    if !matches!(read.kind, RigJointKind::Rigid | RigJointKind::Free) {
      read.friction = joint.friction.filter(|it| it.is_finite()).map_or(0.0, |it| it.max(0.0));
    }

    if joint.ik_flags & Self::BREAKABLE_FLAG != 0 {
      let read_strength = |strength: f32| Some(strength).filter(|it| it.is_finite() && *it >= 0.0);

      read.break_force = read_strength(joint.break_force);
      read.break_torque = read_strength(joint.break_torque);
    }

    Some(read)
  }

  /// Reads a turn about X, which means the same in both spaces. The file holds each limit negated and the two swapped.
  fn read_kept(limit: &SkeletonJointLimit) -> Option<JointLimit> {
    Self::read_turn(-limit.max, -limit.min)
  }

  /// Reads a turn about Y or Z, which goes the other way round with X mirrored.
  fn read_mirrored(limit: &SkeletonJointLimit) -> Option<JointLimit> {
    Self::read_turn(limit.min, limit.max)
  }

  fn read_slide(limit: &SkeletonJointLimit) -> Option<JointLimit> {
    Some(JointLimit {
      minimum: -limit.max,
      maximum: -limit.min,
    })
    .filter(|it| (it.minimum != 0.0 || it.maximum != 0.0) && it.minimum <= it.maximum)
  }

  /// Creates a limit from radians, or `None` for one that holds the axis still, as one with the greatest first does.
  fn read_turn(minimum: f32, maximum: f32) -> Option<JointLimit> {
    if minimum == 0.0 && maximum == 0.0 || minimum > maximum {
      None
    } else if maximum - minimum >= TAU - Self::TURN_TOLERANCE {
      Some(Self::FREE)
    } else {
      Some(JointLimit {
        minimum: Self::convert_to_degrees(minimum),
        maximum: Self::convert_to_degrees(maximum),
      })
    }
  }

  /// Converts in double precision, so that whole degrees stay whole.
  fn convert_to_degrees(radians: f32) -> f32 {
    f64::from(radians).to_degrees() as f32
  }
}
