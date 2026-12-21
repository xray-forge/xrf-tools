//! Holds where a ray meets each kind of bone shape, as `CCF_Skeleton` tests them.

use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind};

use crate::hit_box::body_ray::BodyRay;
use crate::hit_box::hit_box::HitBox;

/// A shape of `kind` about the bone's origin: a box 1 m across, a sphere 0.5 m wide or a cylinder up `y` 2 m long and
/// 0.5 m wide.
fn hit_box(kind: SkeletonBoneShapeKind) -> HitBox {
  HitBox {
    bone: 0,
    shape: SkeletonBoneShape {
      kind,
      flags: 0,
      obb: Obb {
        rotation: [
          Vector3d::new(1.0, 0.0, 0.0),
          Vector3d::new(0.0, 1.0, 0.0),
          Vector3d::new(0.0, 0.0, 1.0),
        ],
        center: Vector3d::new(0.0, 0.0, 0.0),
        half_extents: Vector3d::new(0.5, 0.5, 0.5),
      },
      sphere: Sphere {
        center: Vector3d::new(0.0, 0.0, 0.0),
        radius: 0.5,
      },
      cylinder: Cylinder {
        center: Vector3d::new(0.0, 0.0, 0.0),
        direction: Vector3d::new(0.0, 1.0, 0.0),
        height: 2.0,
        radius: 0.5,
      },
    },
    material: String::from("flesh"),
  }
}

fn cast(kind: SkeletonBoneShapeKind, (start, direction, range): (Vec3, Vec3, f32)) -> Option<f32> {
  hit_box(kind).cast_ray(
    &Mat4::IDENTITY,
    BodyRay {
      start,
      direction,
      range,
    },
  )
}

#[test]
fn a_ray_meets_a_box_where_it_enters_or_at_once_from_inside() {
  let met: Option<f32> = cast(SkeletonBoneShapeKind::Box, (Vec3::new(-3.0, 0.0, 0.0), Vec3::X, 10.0));

  assert!(met.is_some_and(|distance| (distance - 2.5).abs() < 1e-5), "{met:?}");
  assert_eq!(cast(SkeletonBoneShapeKind::Box, (Vec3::ZERO, Vec3::X, 10.0)), Some(0.0));
  assert_eq!(
    cast(SkeletonBoneShapeKind::Box, (Vec3::new(-3.0, 0.0, 0.0), Vec3::X, 2.0)),
    None
  );
  assert_eq!(
    cast(SkeletonBoneShapeKind::Box, (Vec3::new(-3.0, 1.0, 0.0), Vec3::X, 10.0)),
    None
  );
}

#[test]
fn a_box_turned_and_moved_with_its_bone_is_met_where_it_stands() {
  let bone: Mat4 =
    Mat4::from_translation(Vec3::new(0.0, 0.0, 5.0)) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_4);
  let met: Option<f32> = hit_box(SkeletonBoneShapeKind::Box).cast_ray(
    &bone,
    BodyRay {
      start: Vec3::new(0.1, 0.0, 0.0),
      direction: Vec3::Z,
      range: 10.0,
    },
  );

  // Turned an eighth, its edge points back along the way half a diagonal short of its centre, and its faces fall back
  // from the edge at 45 degrees, so a ray 0.1 m beside the edge meets one 0.1 m further on.
  assert!(
    met.is_some_and(|distance| (distance - (5.0 - 0.5_f32.sqrt() + 0.1)).abs() < 1e-4),
    "{met:?}"
  );
}

#[test]
fn a_ray_meets_a_sphere_where_it_enters_or_leaves_from_inside() {
  let met: Option<f32> = cast(
    SkeletonBoneShapeKind::Sphere,
    (Vec3::new(-2.0, 0.0, 0.0), Vec3::X, 10.0),
  );

  assert!(met.is_some_and(|distance| (distance - 1.5).abs() < 1e-5), "{met:?}");

  let inside: Option<f32> = cast(SkeletonBoneShapeKind::Sphere, (Vec3::ZERO, Vec3::X, 10.0));

  assert!(
    inside.is_some_and(|distance| (distance - 0.5).abs() < 1e-5),
    "{inside:?}"
  );
  assert_eq!(
    cast(SkeletonBoneShapeKind::Sphere, (Vec3::new(-2.0, 0.0, 0.0), Vec3::X, 1.0)),
    None
  );
  assert_eq!(
    cast(SkeletonBoneShapeKind::Sphere, (Vec3::new(2.0, 0.0, 0.0), Vec3::X, 10.0)),
    None
  );
}

#[test]
fn a_ray_meets_a_cylinder_by_its_wall_or_its_cap() {
  let wall: Option<f32> = cast(
    SkeletonBoneShapeKind::Cylinder,
    (Vec3::new(-2.0, 0.5, 0.0), Vec3::X, 10.0),
  );
  let cap: Option<f32> = cast(
    SkeletonBoneShapeKind::Cylinder,
    (Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y, 10.0),
  );
  let slant: Vec3 = Vec3::new(1.0, -1.0, 0.0).normalize();
  let slanted: Option<f32> = cast(
    SkeletonBoneShapeKind::Cylinder,
    (Vec3::new(-1.0, 2.0, 0.0), slant, 10.0),
  );

  assert!(wall.is_some_and(|distance| (distance - 1.5).abs() < 1e-5), "{wall:?}");
  assert!(cap.is_some_and(|distance| (distance - 4.0).abs() < 1e-5), "{cap:?}");
  // Down at 45 degrees from a metre off and a metre above the top, it meets the top cap at its centre, √2 m along.
  assert!(
    slanted.is_some_and(|distance| (distance - 2.0_f32.sqrt()).abs() < 1e-4),
    "{slanted:?}"
  );
  assert_eq!(
    cast(
      SkeletonBoneShapeKind::Cylinder,
      (Vec3::new(-2.0, 1.5, 0.0), Vec3::X, 10.0)
    ),
    None
  );
}

#[test]
fn a_shape_reports_its_centre_where_its_bone_stands_it() {
  let bone: Mat4 = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));

  assert_eq!(
    hit_box(SkeletonBoneShapeKind::Sphere).get_center(&bone),
    Vec3::new(1.0, 2.0, 3.0)
  );
}
