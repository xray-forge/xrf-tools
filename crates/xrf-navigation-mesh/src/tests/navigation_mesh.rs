use xrf_math::glam::{Vec2, Vec3};

use crate::tests::fixtures::{CELL_SIZE, CORNER, FloorPlan};
use crate::{NavigationMesh, NavigationPolygonId};

/// Returns the place `column` and `row` cells from the level's corner, at `height`.
fn at(column: f32, row: f32, height: f32) -> Vec3 {
  Vec3::new(CORNER.x + column * CELL_SIZE, height, CORNER.y + row * CELL_SIZE)
}

#[test]
fn the_nearest_polygon_is_the_floor_nearest_in_height() {
  let mut plan: FloorPlan = FloorPlan::new(10, 10, |_, _| Some(0.0));

  plan.add_floor(10, 10, |_, _| Some(3.0));

  let mesh: NavigationMesh = plan.build().1;
  let height = |point: Vec3| {
    let id: NavigationPolygonId = mesh.find_nearest_polygon(point, 0.0, 2.0)?;

    Some(mesh.get_polygon(id).get_height(Vec2::new(point.x, point.z)))
  };

  assert_eq!(height(at(5.0, 5.0, 1.0)), Some(0.0));
  assert_eq!(height(at(5.0, 5.0, 2.0)), Some(3.0));
  assert_eq!(height(at(5.0, 5.0, 6.0)), None);
}

#[test]
fn the_nearest_polygon_may_lie_in_the_next_tile_or_beside_the_level() {
  // The second tile starts at column 32, and only it has ground.
  let mesh: NavigationMesh = FloorPlan::new(40, 4, |column, _| (column >= 32).then_some(0.0))
    .build()
    .1;

  assert!(mesh.find_nearest_polygon(at(31.0, 2.0, 0.0), 1.0, 1.0).is_some());
  assert!(mesh.find_nearest_polygon(at(31.0, 2.0, 0.0), 0.5, 1.0).is_none());
  assert!(mesh.find_nearest_polygon(at(36.0, -1.0, 0.0), 1.0, 1.0).is_some());
  assert!(mesh.find_nearest_polygon(at(-500.0, -500.0, 0.0), 1.0, 1.0).is_none());
  assert!(mesh.find_nearest_polygon(Vec3::NAN, 1.0, 1.0).is_none());
}

#[test]
fn a_box_finds_the_polygons_of_the_tiles_it_touches() {
  let mesh: NavigationMesh = FloorPlan::new(96, 32, |_, _| Some(0.0)).build().1;
  let count = |first: f32, last: f32| {
    let (first, last): (Vec3, Vec3) = (at(first, 1.0, 0.0), at(last, 2.0, 0.0));

    mesh
      .find_polygons(Vec2::new(first.x, first.z), Vec2::new(last.x, last.z))
      .count()
  };

  assert_eq!(count(-9.0, 200.0), mesh.get_polygon_count());
  assert_eq!(count(33.0, 34.0) * 3, mesh.get_polygon_count());
  assert_eq!(count(31.0, 34.0) * 3, mesh.get_polygon_count() * 2);
  assert_eq!(count(100.0, 200.0), 0);
}

#[test]
fn walls_are_the_outline_and_what_an_opening_leaves_of_an_edge() {
  let measure = |plan: &FloorPlan| -> f32 {
    let mesh: NavigationMesh = plan.build().1;

    mesh
      .get_polygon_ids()
      .flat_map(|id| mesh.get_polygon(id).find_walls())
      .map(|[start, end]| start.distance(end) / CELL_SIZE)
      .sum()
  };
  let mut plan: FloorPlan = FloorPlan::new(40, 4, |_, _| Some(0.0));

  assert!((measure(&plan) - 88.0).abs() < 0.1, "{}", measure(&plan));

  // Part of the line between two tiles, seen from both its sides.
  plan.add_wall((31, 1), (32, 1));

  assert!((measure(&plan) - 90.0).abs() < 0.1, "{}", measure(&plan));
}
