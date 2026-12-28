use xrf_math::glam::Vec3;

use crate::fixtures::FloorPlan;
use crate::tests::fixtures::at;
use crate::{NavigationLocation, NavigationMesh};

fn assert_step(mesh: &NavigationMesh, from: Vec3, to: Vec3, end: Vec3) {
  let stood: NavigationLocation = mesh.find_standing(from).expect("ground");
  let stepped: NavigationLocation = mesh.move_along(stood, to);

  assert!(
    stepped.position.abs_diff_eq(end, 1e-3),
    "{from} to {to} ends at {}, not {end}",
    stepped.position
  );
  assert!(
    mesh
      .find_standing(stepped.position)
      .is_some_and(|found| found.position.abs_diff_eq(stepped.position, 1e-4)),
    "stood on again"
  );
}

#[test]
fn a_step_slides_along_a_wall_and_stops_in_a_corner() {
  // An L of ground round a block of 32 cells, over several tiles.
  let mesh: NavigationMesh = FloorPlan::new(64, 64, |column, row| (column < 32 || row < 32).then_some(0.0))
    .build()
    .1;

  assert_step(&mesh, at(5.0, 5.0, 0.0), at(6.0, 5.5, 0.0), at(6.0, 5.5, 0.0));
  assert_step(&mesh, at(31.8, 40.0, 0.0), at(32.4, 40.5, 0.0), at(32.0, 40.5, 0.0));
  assert_step(&mesh, at(0.2, 0.3, 0.0), at(-0.5, -0.5, 0.0), at(0.0, 0.0, 0.0));
  assert_step(&mesh, at(32.0, 40.0, 0.0), at(33.0, 40.0, 0.0), at(32.0, 40.0, 0.0));
}

#[test]
fn a_step_passes_no_thin_wall_and_no_ledge() {
  let mut plan: FloorPlan = FloorPlan::new(12, 12, |column, _| Some(if column < 9 { 0.0 } else { -3.0 })).with_drops();

  for row in 0..12 {
    plan.add_wall((4, row), (5, row));
  }

  let mesh: NavigationMesh = plan.build().1;

  assert_step(&mesh, at(4.9, 6.0, 0.0), at(5.2, 6.3, 0.0), at(5.0, 6.3, 0.0));
  assert_step(&mesh, at(8.9, 6.0, 0.0), at(9.2, 6.0, 0.0), at(9.0, 6.0, 0.0));
}
