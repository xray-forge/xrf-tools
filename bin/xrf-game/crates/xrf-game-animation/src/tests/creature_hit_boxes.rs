//! Holds which bone shapes a shot can strike and where a posed creature stands them.

use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::time::Duration;

use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_ogf::{OgfBone, OgfBoneIkData, OgfJointIkData};
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit};
use xrf_visual::AnimatedSkeleton;

use crate::gait::creature_kind::CreatureKind;
use crate::hit::creature_hit_boxes::CreatureHitBoxes;
use crate::hit::hit_box::HitBox;
use crate::motion::creature_cycle::CreatureCycle;
use crate::motion::creature_motion::CreatureMotion;

const ZERO: Vector3d = Vector3d { x: 0.0, y: 0.0, z: 0.0 };

fn bone(name: &str, parent: &str) -> OgfBone {
  OgfBone {
    name: String::from(name),
    parent: String::from(parent),
    obb: Obb {
      rotation: [ZERO; 3],
      center: ZERO,
      half_extents: ZERO,
    },
  }
}

/// A bone record bound at `position`, unturned, with a shape of `kind` carrying `flags`.
fn record(position: Vector3d, (kind, flags): (SkeletonBoneShapeKind, u16), material: &str) -> OgfBoneIkData {
  OgfBoneIkData {
    version: 1,
    game_material: String::from(material),
    shape: SkeletonBoneShape {
      kind,
      flags,
      obb: Obb {
        rotation: [
          Vector3d::new(1.0, 0.0, 0.0),
          Vector3d::new(0.0, 1.0, 0.0),
          Vector3d::new(0.0, 0.0, 1.0),
        ],
        center: ZERO,
        half_extents: Vector3d::new(0.2, 0.2, 0.2),
      },
      sphere: Sphere {
        center: ZERO,
        radius: 0.1,
      },
      cylinder: Cylinder {
        center: ZERO,
        direction: ZERO,
        height: 0.0,
        radius: 0.0,
      },
    },
    joint: OgfJointIkData {
      kind: SkeletonJointKind::None,
      limits: core::array::from_fn(|_| SkeletonJointLimit {
        min: 0.0,
        max: 0.0,
        spring_factor: 0.0,
        damping_factor: 0.0,
      }),
      spring_factor: 0.0,
      damping_factor: 0.0,
      ik_flags: 0,
      break_force: 0.0,
      break_torque: 0.0,
      friction: Some(0.0),
    },
    bind_rotation: ZERO,
    bind_position: position,
    mass: 0.0,
    center_of_mass: ZERO,
  }
}

/// A root without a shape, a spine with a box 0.4 m across a metre up and one forward of it, and a head above with a
/// sphere marked not pickable; no motions, so every pose is the binds.
fn hit_boxes() -> CreatureHitBoxes {
  let bones: Vec<OgfBone> = vec![bone("root", ""), bone("spine", "root"), bone("head", "spine")];
  let records: Vec<OgfBoneIkData> = vec![
    record(ZERO, (SkeletonBoneShapeKind::None, 0), "bone"),
    record(Vector3d::new(0.0, 1.0, 1.0), (SkeletonBoneShapeKind::Box, 0), "flesh"),
    record(
      Vector3d::new(0.0, 0.5, 0.0),
      (SkeletonBoneShapeKind::Sphere, SkeletonBoneShape::NO_PICKABLE_FLAG),
      "head",
    ),
  ];
  let skeleton: AnimatedSkeleton =
    AnimatedSkeleton::new(&bones, &records, Vec::new()).expect("expect the records to pair with the bones");

  CreatureHitBoxes::new(Arc::new(skeleton))
}

#[test]
fn keeps_the_shapes_a_shot_can_strike_with_their_bones_and_materials() {
  let hit_boxes: CreatureHitBoxes = hit_boxes();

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
  let hit_boxes: CreatureHitBoxes = hit_boxes();
  let motion: CreatureMotion = CreatureMotion::begin(CreatureKind::Stalker, CreatureCycle::Walk, (40, 1.0));
  let poses: Vec<Mat4> = hit_boxes.pose(
    &motion,
    (100, Duration::from_millis(10)),
    (Vec3::new(10.0, 0.0, 5.0), Vec3::new(0.0, FRAC_PI_2, 0.0)),
  );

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
  let hit_boxes: CreatureHitBoxes = hit_boxes();

  assert!(
    (hit_boxes.get_reach() - (2.0_f32.sqrt() + 0.12_f32.sqrt())).abs() < 1e-5,
    "{}",
    hit_boxes.get_reach()
  );
}

// A ray along `+z` at the spine's height enters its box 0.2 m short of its centre; one a metre higher passes over.
#[test]
fn casts_a_ray_against_the_posed_boxes() {
  let hit_boxes: CreatureHitBoxes = hit_boxes();
  let motion: CreatureMotion = CreatureMotion::begin(CreatureKind::Stalker, CreatureCycle::Walk, (0, 1.0));
  let poses: Vec<Mat4> = hit_boxes.pose(&motion, (0, Duration::from_millis(10)), (Vec3::ZERO, Vec3::ZERO));
  let met: Vec<(usize, f32)> = hit_boxes.cast_ray(&poses, (Vec3::new(0.0, 1.0, -5.0), Vec3::Z, 20.0));

  assert_eq!(met.len(), 1);
  assert_eq!(met[0].0, 0);
  assert!((met[0].1 - 5.8).abs() < 1e-4, "{}", met[0].1);
  assert!(
    hit_boxes
      .cast_ray(&poses, (Vec3::new(0.0, 2.0, -5.0), Vec3::Z, 20.0))
      .is_empty()
  );
}
