use std::f32::consts::{FRAC_PI_2, PI};

use xray_ogf::OgfJointIkData;
use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_skeleton::SkeletonJointKind;
use xrf_math::Vector3d;
use xrf_model_definition::{JointLimit, RigJoint, RigJointKind};

use crate::definition::joint_reader::JointReader;

/// Creates a joint of `kind` from ranges as an author sets them, which the file negates and swaps.
fn joint(kind: SkeletonJointKind, ranges: [(f32, f32); 3]) -> OgfJointIkData {
  let mut joint: OgfJointIkData = OgfSkeletonFixture::render_bind(Vector3d::ZERO, Vector3d::ZERO).joint;

  joint.kind = kind;

  for (limit, (from, to)) in joint.limits.iter_mut().zip(ranges) {
    limit.min = -to;
    limit.max = -from;
  }

  joint
}

fn limit(minimum: f32, maximum: f32) -> Option<JointLimit> {
  Some(JointLimit { minimum, maximum })
}

#[test]
fn turns_the_limits_about_the_two_axes_that_mirroring_x_turns_round() {
  let read: Option<RigJoint> = JointReader::read(&joint(
    SkeletonJointKind::Joint,
    [(-FRAC_PI_2, 0.0), (0.0, FRAC_PI_2), (0.0, 0.0)],
  ));

  assert_eq!(
    read,
    Some(RigJoint {
      kind: RigJointKind::Ball,
      angular_limits: [limit(-90.0, 0.0), limit(-90.0, 0.0), None],
      ..RigJoint::default()
    })
  );
}

#[test]
fn reads_a_whole_turn_as_free() {
  let read: Option<RigJoint> = JointReader::read(&joint(SkeletonJointKind::Joint, [(-PI, PI), (0.0, 0.0), (0.0, 0.0)]));

  assert_eq!(
    read.map(|it| it.angular_limits),
    Some([limit(-180.0, 180.0), None, None])
  );
}

#[test]
fn slides_along_z_as_far_as_the_author_set() {
  let read: Option<RigJoint> = JointReader::read(&joint(
    SkeletonJointKind::Slider,
    [(0.0, 0.5), (0.0, FRAC_PI_2), (1.0, 2.0)],
  ));

  assert_eq!(
    read,
    Some(RigJoint {
      kind: RigJointKind::Slider,
      angular_limits: [None, None, limit(-90.0, 0.0)],
      linear_limit_z: limit(0.0, 0.5),
      ..RigJoint::default()
    })
  );
}

#[test]
fn holds_an_axis_whose_greatest_limit_comes_first() {
  let ranges: [(f32, f32); 3] = [(0.5, -0.5), (0.0, FRAC_PI_2), (0.0, 0.0)];
  let ball: Option<RigJoint> = JointReader::read(&joint(SkeletonJointKind::Joint, ranges));
  let slider: Option<RigJoint> = JointReader::read(&joint(SkeletonJointKind::Slider, ranges));

  assert_eq!(ball.map(|it| it.angular_limits), Some([None, limit(-90.0, 0.0), None]));
  assert_eq!(slider.map(|it| it.linear_limit_z), Some(None));
}

#[test]
fn leaves_out_what_a_joint_does_not_use() {
  let mut rigid: OgfJointIkData = joint(SkeletonJointKind::Rigid, [(-1.0, 1.0); 3]);

  rigid.friction = Some(1e30);
  rigid.break_force = 100.0;

  assert_eq!(JointReader::read(&rigid), Some(RigJoint::default()));

  rigid.ik_flags = 1;

  assert_eq!(JointReader::read(&rigid).and_then(|it| it.break_force), Some(100.0));
}

#[test]
fn reads_no_joint_from_a_record_of_garbage() {
  assert_eq!(
    JointReader::read(&joint(SkeletonJointKind::Unknown(67_108_864), [(0.0, 0.0); 3])),
    None
  );
  assert_eq!(
    JointReader::read(&joint(
      SkeletonJointKind::Joint,
      [(0.0, f32::NAN), (0.0, 0.0), (0.0, 0.0)]
    )),
    None
  );
}
