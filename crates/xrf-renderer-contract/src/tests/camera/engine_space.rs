use xrf_math::glam::{Mat4, Quat, Vec3};

use crate::camera::engine_space::EngineSpace;

// A transform mirrored into the other space places every point mirrored, and mirrored back is itself.
#[test]
fn mirrors_a_transform_as_it_mirrors_the_points_it_places() {
  let transform: Mat4 = Mat4::from_rotation_translation(Quat::from_rotation_y(0.7), Vec3::new(1.0, 2.0, 3.0));
  let mirrored: Mat4 = EngineSpace::mirror_transform(transform);
  let point: Vec3 = Vec3::new(0.3, -0.5, 0.8);

  assert!(
    mirrored
      .transform_point3(EngineSpace::mirror(point))
      .abs_diff_eq(EngineSpace::mirror(transform.transform_point3(point)), 1e-6)
  );
  assert!(EngineSpace::mirror_transform(mirrored).abs_diff_eq(transform, 1e-6));
}
