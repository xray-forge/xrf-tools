//! Faces that a swept sphere touches on each kind of bone shape.

use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_skeleton::HitShape;

use crate::hit_box::body_ray::BodyRay;
use crate::hit_box::hit_box::HitBox;

const RADIUS: f32 = 0.05;

/// As long and slim as a thigh.
const THIGH: HitShape = HitShape::Box(Obb {
  rotation: [Vector3d::X, Vector3d::Y, Vector3d::Z],
  center: Vector3d::ZERO,
  half_extents: Vector3d::new(0.07, 0.22, 0.07),
});

const CYLINDER: HitShape = HitShape::Cylinder(Cylinder {
  center: Vector3d::ZERO,
  direction: Vector3d::Y,
  height: 2.0,
  radius: 0.5,
});

const SPHERE: HitShape = HitShape::Sphere(Sphere {
  center: Vector3d::ZERO,
  radius: 0.5,
});

fn sweep(shape: HitShape, bone: &Mat4, start: Vec3, motion: Vec3) -> Option<(f32, Vec3)> {
  HitBox {
    bone: 0,
    shape,
    material: String::from("flesh"),
  }
  .sweep_sphere(
    bone,
    BodyRay {
      start,
      direction: motion.normalize(),
      range: motion.length(),
    },
    RADIUS,
  )
}

#[test]
fn a_falling_ball_meets_the_front_of_a_limb_all_the_way_down() {
  for height in [-0.2, -0.1, 0.0, 0.1, 0.2] {
    let face: Vec3 = Vec3::new(-0.07 - RADIUS, height, 0.0);
    let motion: Vec3 = Vec3::new(1.0, -1.0, 0.0);
    let (distance, normal) = sweep(THIGH, &Mat4::IDENTITY, face - motion, motion * 2.0).expect("the front");

    assert!((distance - 2.0_f32.sqrt()).abs() < 1e-4, "{height}: {distance}");
    assert!(normal.abs_diff_eq(Vec3::NEG_X, 1e-5), "{height}: {normal}");
  }
}

#[test]
fn a_ball_is_stopped_by_an_edge_that_its_centre_would_pass() {
  let start: Vec3 = Vec3::new(-1.0, 0.0, 0.07 + 0.5 * RADIUS);

  assert!(sweep(THIGH, &Mat4::IDENTITY, start, Vec3::X * 2.0).is_some());
  assert_eq!(
    sweep(THIGH, &Mat4::IDENTITY, start + Vec3::Z * RADIUS, Vec3::X * 2.0),
    None
  );
}

#[test]
fn a_face_turns_with_its_bone() {
  let bone: Mat4 = Mat4::from_translation(Vec3::X * 3.0) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
  let (distance, normal) = sweep(THIGH, &bone, Vec3::ZERO, Vec3::X * 5.0).expect("the limb");

  assert!((distance - 2.88).abs() < 1e-4, "{distance}");
  assert!(normal.abs_diff_eq(Vec3::NEG_X, 1e-5), "{normal}");
}

#[test]
fn a_cylinder_is_met_on_its_wall_and_its_caps_and_a_sphere_all_round() {
  let meet = |shape: HitShape, start: Vec3| sweep(shape, &Mat4::IDENTITY, start, -start).expect("a face");
  let (wall, wall_normal) = meet(CYLINDER, Vec3::X * 3.0);
  let (cap, cap_normal) = meet(CYLINDER, Vec3::Y * 3.0);
  let (round, round_normal) = meet(SPHERE, Vec3::Z * 3.0);

  assert!((wall - 2.45).abs() < 1e-4 && wall_normal.abs_diff_eq(Vec3::X, 1e-4));
  assert!((cap - 1.95).abs() < 1e-4 && cap_normal.abs_diff_eq(Vec3::Y, 1e-4));
  assert!((round - 2.45).abs() < 1e-4 && round_normal.abs_diff_eq(Vec3::Z, 1e-4));
}

#[test]
fn a_ball_that_overlaps_a_face_is_stopped_only_when_it_moves_into_it() {
  let overlapping: Vec3 = Vec3::X * (0.5 + 0.5 * RADIUS);

  for shape in [CYLINDER, SPHERE] {
    let met: Option<(f32, Vec3)> = sweep(shape.clone(), &Mat4::IDENTITY, overlapping, Vec3::NEG_X);

    assert!(met.is_some_and(|(distance, normal)| distance == 0.0 && normal.abs_diff_eq(Vec3::X, 1e-5)));
    assert_eq!(sweep(shape.clone(), &Mat4::IDENTITY, overlapping, Vec3::X), None);
    assert_eq!(
      sweep(shape, &Mat4::IDENTITY, Vec3::X * 0.4, Vec3::NEG_X),
      None,
      "its centre is inside"
    );
  }
}
