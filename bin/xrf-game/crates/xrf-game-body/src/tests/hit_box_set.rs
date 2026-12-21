//! Holds which bone shapes a shot can strike and where a posed creature stands them.

use std::f32::consts::FRAC_PI_2;

use xrf_math::glam::{Mat4, Vec3};
use xrf_skeleton::SkeletonBoneShapeKind;

use crate::fixtures::fixture_skeletons::FixtureSkeletons;
use crate::hit_box::body_ray::BodyRay;
use crate::hit_box::hit_box::HitBox;
use crate::hit_box::hit_box_set::HitBoxSet;
use crate::pose::pose_clip::PoseClip;
use crate::pose::pose_sampler::PoseSampler;

fn hit_boxes() -> HitBoxSet {
  HitBoxSet::new(FixtureSkeletons::skeleton())
}

/// A walk the fixture skeleton lacks, half a second in: its bones stay at their binds.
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
  let hit_boxes: HitBoxSet = hit_boxes();

  assert_eq!(
    hit_boxes
      .get_boxes()
      .iter()
      .map(|HitBox { bone, shape, material }| (*bone, shape.kind, material.as_str()))
      .collect::<Vec<_>>(),
    [(1, SkeletonBoneShapeKind::Box, "flesh")]
  );
}

// Facing a quarter turn, `+z` turns to `-x` as `ObjectPlace::get_facing` reads a heading: the spine's metre forward
// lands a metre along `-x` of the creature, its metre up stays up.
#[test]
fn stands_each_box_on_its_bone_where_the_creature_stands_and_faces() {
  let hit_boxes: HitBoxSet = hit_boxes();
  let poses: Vec<Mat4> = hit_boxes.pose(&walking(), Vec3::new(10.0, 0.0, 5.0), Vec3::new(0.0, FRAC_PI_2, 0.0));

  assert_eq!(poses.len(), 1);
  assert!(
    poses[0].w_axis.truncate().abs_diff_eq(Vec3::new(9.0, 1.0, 5.0), 1e-5),
    "the spine stands at {}",
    poses[0].w_axis
  );
  assert!(
    poses[0].transform_vector3(Vec3::Z).abs_diff_eq(Vec3::NEG_X, 1e-5),
    "the spine faces as the creature does"
  );
}

// The box's bind stands √2 m from the place and its corner 0.35 m from its centre.
#[test]
fn reaches_as_far_as_its_bind_pose_stands_a_shape() {
  let hit_boxes: HitBoxSet = hit_boxes();

  assert!(
    (hit_boxes.get_reach() - (2.0_f32.sqrt() + 0.12_f32.sqrt())).abs() < 1e-5,
    "{}",
    hit_boxes.get_reach()
  );
}

// A ray along `+z` at the spine's height enters its box 0.2 m short of its centre; one a metre higher passes over.
#[test]
fn casts_a_ray_against_the_posed_boxes() {
  let hit_boxes: HitBoxSet = hit_boxes();
  let poses: Vec<Mat4> = hit_boxes.pose(&PoseSampler::default(), Vec3::ZERO, Vec3::ZERO);
  let met: Vec<(usize, f32)> = hit_boxes.cast_ray(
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
    hit_boxes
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
  let hit_boxes: HitBoxSet = hit_boxes();

  assert_eq!(hit_boxes.get_bone_name(1), Some("spine"));
  assert_eq!(hit_boxes.get_bone_name(3), None);
}
