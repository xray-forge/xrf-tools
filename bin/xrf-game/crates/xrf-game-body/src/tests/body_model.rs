//! Bone shapes that a shot can strike, and their places on a posed creature.

use std::f32::consts::FRAC_PI_2;

use xrf_math::glam::{Mat4, Vec3};
use xrf_skeleton::HitShape;

use crate::fixtures::fixture_skeletons::FixtureSkeletons;
use crate::hit_box::body_ray::BodyRay;
use crate::hit_box::hit_box::HitBox;
use crate::model::body_model::BodyModel;
use crate::pose::pose_clip::PoseClip;
use crate::pose::pose_sampler::PoseSampler;

fn model() -> BodyModel {
  BodyModel::new(FixtureSkeletons::skeleton())
}

fn walking() -> PoseSampler<'static> {
  PoseSampler {
    clips: vec![PoseClip {
      name: "norm_torso_0_walk_0",
      fallback: None,
    }],
    played: 0.5,
  }
}

#[test]
fn keeps_the_shapes_a_shot_can_strike_with_their_bones_and_materials() {
  let model: BodyModel = model();

  let [HitBox { bone, shape, material }] = model.get_boxes() else {
    panic!("one shape, not {:?}", model.get_boxes());
  };

  assert_eq!((*bone, material.as_str()), (1, "flesh"));
  assert!(matches!(shape, HitShape::Box(_)), "{shape:?}");
}

// A creature that faces a quarter turn turns `+z` to `-x`, as `ObjectPlace::get_facing` reads a heading. The spine's
// box a metre ahead lies a metre along `-x`, and its height stays.
#[test]
fn stands_each_bone_where_the_creature_stands_and_faces() {
  let model: BodyModel = model();
  let poses: Vec<Mat4> = model.pose(&walking(), Vec3::new(10.0, 0.0, 5.0), Vec3::new(0.0, FRAC_PI_2, 0.0));

  assert_eq!(poses.len(), 3);
  assert!(
    poses[1].w_axis.truncate().abs_diff_eq(Vec3::new(9.0, 1.0, 5.0), 1e-5),
    "the spine stands at {}",
    poses[1].w_axis
  );
  assert!(
    poses[1].transform_vector3(Vec3::Z).abs_diff_eq(Vec3::NEG_X, 1e-5),
    "the spine faces as the creature does"
  );
}

// The bind place of the box is √2 m from the creature, and its corner 0.35 m from its centre.
#[test]
fn reaches_as_far_as_its_bind_pose_stands_a_shape() {
  let model: BodyModel = model();

  assert!(
    (model.get_reach() - (2.0_f32.sqrt() + 0.12_f32.sqrt())).abs() < 1e-5,
    "{}",
    model.get_reach()
  );
}

// A ray along `+z` at the spine's height enters its box 0.2 m before the centre. One a metre higher passes over.
#[test]
fn casts_a_ray_against_the_posed_boxes() {
  let model: BodyModel = model();
  let poses: Vec<Mat4> = model.pose(&PoseSampler::default(), Vec3::ZERO, Vec3::ZERO);
  let met: Vec<(usize, f32)> = model.cast_ray(
    &poses,
    BodyRay {
      start: Vec3::new(0.0, 1.0, -5.0),
      direction: Vec3::Z,
      range: 20.0,
    },
  );

  assert_eq!(met.len(), 1);
  assert_eq!(met[0].0, 0);
  assert!((met[0].1 - 5.8).abs() < 1e-4, "{}", met[0].1);
  assert!(
    model
      .cast_ray(
        &poses,
        BodyRay {
          start: Vec3::new(0.0, 2.0, -5.0),
          direction: Vec3::Z,
          range: 20.0,
        },
      )
      .is_empty()
  );
}

#[test]
fn names_a_struck_bone_by_the_skeleton() {
  let model: BodyModel = model();

  assert_eq!(model.get_bone_name(1), Some("spine"));
  assert_eq!(model.get_bone_name(3), None);
}
