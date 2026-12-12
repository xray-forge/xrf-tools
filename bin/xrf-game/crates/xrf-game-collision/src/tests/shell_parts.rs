//! Builds a visual's shell from its bones' shapes in the bind pose, or from the box its header declares.

use xrf_math::glam::{Quat, Vec3};
use xrf_math::{Aabb, Vector3d};
use xrf_physics::ObstaclePart;
use xrf_visual::AnimatedSkeleton;

use crate::fixtures::fixture_shells::FixtureShells;
use crate::shell::shell_parts::ShellParts;
use crate::shell::shell_source::ShellSource;

#[test]
fn builds_a_boned_visual_from_its_bones_shapes_leaving_out_those_marked_without_physics() {
  let skeleton: std::sync::Arc<AnimatedSkeleton> = FixtureShells::of_fixture()
    .read_skeleton(FixtureShells::BARREL)
    .expect("the barrel's skeleton");
  let parts: Vec<ObstaclePart> = ShellParts::of_skeleton(&skeleton);

  let [
    ObstaclePart::Cylinder {
      center,
      rotation,
      half_height,
      radius,
    },
  ] = parts.as_slice()
  else {
    panic!("expect the root's cylinder alone, not {parts:?}");
  };

  assert!(center.abs_diff_eq(Vec3::new(0.0, 0.5, 0.0), 1e-5), "{center}");
  assert!(rotation.abs_diff_eq(Quat::IDENTITY, 1e-5), "{rotation}");
  assert_eq!((*half_height, *radius), (0.5, 0.3));
}

#[test]
fn builds_a_rigid_visual_as_the_box_its_bounds_span_never_flatter_than_a_sheet() {
  let crate_bounds: Aabb = FixtureShells::of_fixture().bounds[FixtureShells::CRATE];
  let flat: Aabb = Aabb {
    min: Vector3d::new(-1.0, 0.0, -1.0),
    max: Vector3d::new(1.0, 0.0, 1.0),
  };

  assert_eq!(
    ShellParts::of_bounds(&crate_bounds),
    ObstaclePart::Box {
      center: Vec3::new(0.0, 0.5, 0.0),
      rotation: Quat::IDENTITY,
      half_extents: Vec3::splat(0.5),
    }
  );
  assert_eq!(
    ShellParts::of_bounds(&flat),
    ObstaclePart::Box {
      center: Vec3::ZERO,
      rotation: Quat::IDENTITY,
      half_extents: Vec3::new(1.0, 0.005, 1.0),
    }
  );
}
