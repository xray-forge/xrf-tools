use xrf_math::glam::{Vec2, Vec3};

use crate::fixtures::FloorPlan;
use crate::tests::fixtures::at;
use crate::{NavigationLocation, NavigationMesh, NavigationRaycast};

fn stand(mesh: &NavigationMesh, column: f32, row: f32) -> NavigationLocation {
  mesh.find_standing(at(column, row, 0.0)).expect("ground")
}

/// Asserts that a walk between two places, given in cells, ends at `stop`, both ways when that is the far one.
fn assert_walk(mesh: &NavigationMesh, from: [f32; 2], to: [f32; 2], stop: [f32; 2]) {
  let (start, end): (NavigationLocation, NavigationLocation) =
    (stand(mesh, from[0], from[1]), stand(mesh, to[0], to[1]));
  let walk: NavigationRaycast = mesh.raycast(start, end.position);
  let stop: Vec3 = at(stop[0], stop[1], 0.0);

  assert!(
    walk.location.position.abs_diff_eq(stop, 2e-3),
    "{from:?} to {to:?} ends at {}, not {stop}",
    walk.location.position
  );
  assert_eq!(walk.is_blocked, stop != at(to[0], to[1], 0.0), "{from:?} to {to:?}");
  assert_eq!(
    mesh.is_way_clear(start, end.position),
    !walk.is_blocked,
    "{from:?} to {to:?}"
  );
  assert_eq!(
    mesh.is_way_clear(end, start.position),
    !walk.is_blocked,
    "{to:?} to {from:?}"
  );
}

#[test]
fn a_walk_crosses_open_ground_and_ends_at_a_wall() {
  // A block of four cells by four in an open yard of several tiles.
  let mesh: NavigationMesh = FloorPlan::new(70, 40, |column, row| {
    (!(28..32).contains(&column) || !(10..14).contains(&row)).then_some(0.0)
  })
  .build()
  .1;

  assert_walk(&mesh, [2.5, 2.5], [67.5, 37.5], [67.5, 37.5]);
  assert_walk(&mesh, [2.5, 30.0], [67.5, 30.0], [67.5, 30.0]);
  assert_walk(&mesh, [20.0, 12.0], [40.0, 12.0], [28.0, 12.0]);
  assert_walk(&mesh, [40.0, 11.0], [20.0, 13.0], [32.0, 11.8]);
}

#[test]
fn a_walk_along_the_border_of_two_tiles_passes_a_wall_on_one_side() {
  // Blocks on either side of the border at column 32, so neither side alone leads all the way.
  let mesh: NavigationMesh = FloorPlan::new(64, 64, |column, row| {
    let is_block: bool = ((28..32).contains(&column) && (10..14).contains(&row))
      || ((32..36).contains(&column) && (20..24).contains(&row));

    (!is_block).then_some(0.0)
  })
  .build()
  .1;

  assert_walk(&mesh, [32.0, 2.0], [32.0, 40.0], [32.0, 40.0]);
}

#[test]
fn a_walk_gets_to_the_corner_of_several_polygons_and_from_each() {
  let mesh: NavigationMesh = FloorPlan::new(64, 64, |_, _| Some(0.0)).build().1;
  let corner: Vec3 = at(32.0, 32.0, 0.0);
  let from: NavigationLocation = stand(&mesh, 10.0, 12.0);
  let round: Vec<NavigationLocation> = mesh
    .get_polygon_ids()
    .filter(|id| mesh.get_polygon(*id).get_distance(Vec2::new(corner.x, corner.z)) < 1e-3)
    .map(|polygon| NavigationLocation {
      position: corner,
      polygon,
    })
    .collect();

  assert!(round.len() >= 4);

  for to in round {
    assert!(mesh.is_way_clear(from, corner), "{to:?}");
    assert!(mesh.is_way_clear(to, from.position), "{to:?}");
  }
}

#[test]
fn a_walk_may_touch_the_corner_of_a_wall_and_go_along_it() {
  let mesh: NavigationMesh = FloorPlan::new(12, 12, |column, row| {
    (!(4..8).contains(&column) || !(4..8).contains(&row)).then_some(0.0)
  })
  .build()
  .1;

  assert_walk(&mesh, [2.0, 6.0], [6.0, 2.0], [6.0, 2.0]);
  assert_walk(&mesh, [1.0, 4.0], [11.0, 4.0], [11.0, 4.0]);
  assert_walk(&mesh, [2.0, 6.2], [6.2, 2.0], [4.0, 4.2]);
}

#[test]
fn no_walk_passes_between_two_blocks_that_touch_at_a_corner() {
  let mesh: NavigationMesh = FloorPlan::new(8, 8, |column, row| ((column < 4) == (row < 4)).then_some(0.0))
    .build()
    .1;

  assert_walk(&mesh, [2.0, 2.0], [6.0, 6.0], [4.0, 4.0]);
}

#[test]
fn a_walk_ends_at_a_ledge() {
  let mut plan: FloorPlan = FloorPlan::new(10, 6, |column, _| Some(if column < 5 { 0.0 } else { -3.0 }));

  plan.add_link((4, 3), (5, 3));

  let mesh: NavigationMesh = plan.build().1;
  let walk: NavigationRaycast = mesh.raycast(stand(&mesh, 2.0, 3.5), at(8.0, 3.5, -3.0));

  assert!(walk.is_blocked);
  assert!(walk.location.position.abs_diff_eq(at(5.0, 3.5, 0.0), 1e-3));
}

#[test]
fn a_way_is_not_clear_to_a_floor_over_the_one_walked() {
  let mut plan: FloorPlan = FloorPlan::new(12, 6, |_, _| Some(0.0));

  plan.add_floor(4, 6, |_, _| Some(3.0));

  let mesh: NavigationMesh = plan.build().1;
  let from: NavigationLocation = stand(&mesh, 8.0, 3.0);

  assert!(mesh.is_way_clear(from, at(2.0, 3.0, 0.0)));
  assert!(!mesh.is_way_clear(from, at(2.0, 3.0, 3.0)));
}
