//! Shapes of volumes: what is inside once an object turns and moves them.

use std::f32::consts::FRAC_PI_2;

use xray_spawn::Shape;
use xrf_math::glam::{Affine3A, Quat, Vec3};
use xrf_math::{Affine3d, Sphere, Vector3d};

use crate::shape::volume_shape::VolumeShape;

/// Creates a box of `sides` around `center` of its object.
fn create_box(sides: Vec3, center: Vec3) -> Shape {
  Shape::Box(Affine3d {
    x_axis: Vector3d::new(sides.x, 0.0, 0.0),
    y_axis: Vector3d::new(0.0, sides.y, 0.0),
    z_axis: Vector3d::new(0.0, 0.0, sides.z),
    translation: Vector3d::new(center.x, center.y, center.z),
  })
}

#[test]
fn turns_and_moves_a_box_with_its_object() {
  let transform: Affine3A =
    Affine3A::from_rotation_translation(Quat::from_rotation_y(FRAC_PI_2), Vec3::new(100.0, 0.0, 0.0));
  let shape: VolumeShape =
    VolumeShape::place(&create_box(Vec3::new(20.0, 4.0, 2.0), Vec3::ZERO), &transform).expect("a box");

  // Its long side now runs along z.
  assert!(shape.contains(Vec3::new(100.0, 1.9, 9.0)));
  assert!(!shape.contains(Vec3::new(109.0, 0.0, 0.0)));
  assert!(!shape.contains(Vec3::new(100.0, 2.1, 0.0)));

  let (low, high): (Vec3, Vec3) = shape.get_bounds();

  assert!(low.abs_diff_eq(Vec3::new(99.0, -2.0, -10.0), 1e-4), "{low}");
  assert!(high.abs_diff_eq(Vec3::new(101.0, 2.0, 10.0), 1e-4), "{high}");
}

#[test]
fn a_ball_holds_its_surface_and_a_flat_box_nothing() {
  let ball: VolumeShape = VolumeShape::place(
    &Shape::Sphere(Sphere {
      center: Vector3d::new(0.0, 0.0, 0.0),
      radius: 3.0,
    }),
    &Affine3A::from_translation(Vec3::Y),
  )
  .expect("a ball");

  assert!(ball.contains(Vec3::new(0.0, 4.0, 0.0)));
  assert!(!ball.contains(Vec3::new(0.0, 4.01, 0.0)));
  assert_eq!(
    VolumeShape::place(&create_box(Vec3::new(5.0, 0.0, 5.0), Vec3::ZERO), &Affine3A::IDENTITY),
    None
  );
}
