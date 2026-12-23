use xrf_math::glam::{Vec3, Vec3Swizzles};

use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::tests::fixtures::navigation_grid;

/// Asserts `grid` stands `position` on `node` at `height`, within a tenth of a millimetre, keeping its x and z.
fn assert_ground(grid: &NavigationGrid, position: Vec3, hint: Option<u32>, node: u32, height: f32) {
  let found: NavigationLocation = grid
    .project_point(position, hint)
    .unwrap_or_else(|| panic!("no ground under {position}"));

  assert_eq!(found.level_vertex, node, "the node under {position}");
  assert!(
    (found.position.y - height).abs() < 1e-4,
    "{} is not {height} under {position}",
    found.position.y
  );
  assert_eq!(found.position.xz(), position.xz());
}

#[test]
fn stands_a_point_on_the_flat_node_under_it() {
  let grid: NavigationGrid = navigation_grid();

  assert_eq!(grid.get_node_count(), 5);
  assert_eq!(grid.get_size(), 5 * 23 + grid.get_regions().get_size());
  assert_ground(&grid, Vec3::new(0.2, 5.0, -0.3), None, 0, 0.0);
  assert_ground(&grid, Vec3::new(2.0, -4.0, 0.0), None, 4, 1.0);
}

#[test]
fn gives_a_sloped_nodes_plane_at_its_centre_and_corners() {
  let grid: NavigationGrid = navigation_grid();

  assert_ground(&grid, Vec3::new(1.0, 0.0, 0.0), None, 3, 0.5);
  assert_ground(&grid, Vec3::new(0.5, 0.0, -0.5), None, 3, 0.25);
  assert_ground(&grid, Vec3::new(0.5, 0.0, 0.49), None, 3, 0.25);
  assert_ground(&grid, Vec3::new(1.49, 0.0, -0.5), None, 3, 0.745);
  assert_ground(&grid, Vec3::new(1.49, 0.0, 0.49), None, 3, 0.745);
  assert!(
    grid
      .get_height(3, 2.0, 7.0)
      .is_some_and(|height| (height - 1.0).abs() < 1e-4),
    "the plane runs on past its cell"
  );
  assert_eq!(grid.get_height(5, 1.0, 0.0), None, "past the nodes");
}

#[test]
fn takes_a_point_between_two_nodes_by_the_cell_it_rounds_into() {
  let grid: NavigationGrid = navigation_grid();

  // A cell spans half a metre either side of its node, its upper edge the next cell's.
  assert_ground(&grid, Vec3::new(1.499, 0.0, 0.0), None, 3, 0.7495);
  assert_ground(&grid, Vec3::new(1.5, 0.0, 0.0), None, 4, 1.0);
  assert_ground(&grid, Vec3::new(0.499, 0.0, 0.0), None, 0, 0.0);
}

#[test]
fn finds_no_ground_over_a_cell_without_a_node_or_off_the_grid() {
  let grid: NavigationGrid = navigation_grid();

  for position in [
    Vec3::new(3.0, 0.0, 0.0),
    Vec3::new(1.0, 0.0, 1.0),
    Vec3::new(-1.0, 0.0, 0.0),
    Vec3::new(0.0, 0.0, 5.0),
    Vec3::new(9.0, 0.0, -9.0),
  ] {
    assert_eq!(grid.project_point(position, None), None, "{position}");
    assert_eq!(grid.project_point(position, Some(4)), None, "{position} with a hint");
  }
}

#[test]
fn picks_of_stacked_floors_the_highest_no_more_than_a_step_over_the_feet_else_the_lowest() {
  let grid: NavigationGrid = navigation_grid();
  let at = |y: f32| Vec3::new(0.0, y, 1.0);

  assert_ground(&grid, at(0.5), None, 1, 0.0);
  assert_ground(&grid, at(3.2), None, 2, 3.0);
  // Feet the level's faces hold a little under the upper floor stand on it; from further under it, on the lower.
  assert_ground(&grid, at(2.9), None, 2, 3.0);
  assert_ground(&grid, at(1.4), None, 1, 0.0);
  assert_ground(&grid, at(-1.0), None, 1, 0.0);
}

#[test]
fn takes_the_hint_and_its_neighbours_first_and_answers_a_wrong_hint_by_search() {
  let grid: NavigationGrid = navigation_grid();

  assert_ground(&grid, Vec3::new(0.1, 0.0, 0.2), Some(0), 0, 0.0);
  assert_ground(&grid, Vec3::new(1.0, 0.0, 0.0), Some(0), 3, 0.5);
  // Walked in from the ground floor, a point keeps to the floor linked to it whatever its height.
  assert_ground(&grid, Vec3::new(0.0, 3.5, 1.0), Some(0), 1, 0.0);

  // A hint far from the point, or past the nodes, leaves the search to answer.
  assert_ground(&grid, Vec3::new(0.0, 0.0, 0.0), Some(4), 0, 0.0);
  assert_ground(&grid, Vec3::new(0.0, 3.5, 1.0), Some(4), 2, 3.0);
  assert_ground(&grid, Vec3::new(1.0, 0.0, 0.0), Some(u32::MAX), 3, 0.5);
}

#[test]
fn stands_a_creature_no_further_from_the_ground_than_links_lead() {
  let grid: NavigationGrid = navigation_grid();
  let find_height = |y: f32| {
    grid
      .find_standing(Vec3::new(0.0, y, 0.0), None)
      .map(|ground| ground.position.y)
  };

  // Links drop 4 m and climb 1.5 m.
  assert_eq!([3.9, -1.4].map(find_height), [Some(0.0); 2]);
  assert_eq!([4.1, -1.6].map(find_height), [None; 2]);
}

#[test]
fn lands_a_creature_on_the_floor_at_its_feet_or_beside_a_cell_without_one() {
  let grid: NavigationGrid = navigation_grid();
  let land = |x: f32, y: f32, z: f32| {
    grid
      .find_landing(Vec3::new(x, y, z))
      .map(|ground| (ground.level_vertex, ground.position))
  };
  let node = |x: f32, y: f32, z: f32| land(x, y, z).map(|(node, _)| node);

  // Of two floors, the upper one, a little over the feet, and the lower one from well under it.
  assert_eq!(node(0.0, 2.9, 1.0), Some(2));
  assert_eq!(node(0.0, 0.1, 1.0), Some(1));

  // Past node 4's edge, over a cell without one.
  let (node, stood): (u32, Vec3) = land(2.8, 1.0, 0.0).expect("beside it");

  assert_eq!(node, 4);
  assert!(stood.x > 2.4 && stood.x < 2.5, "{stood}");

  // Too far beside it, and too far under.
  assert_eq!(land(3.8, 1.0, 0.0), None);
  assert_eq!(land(2.0, 5.5, 0.0), None);
}

#[test]
fn finds_the_floors_below_the_nearest_first() {
  let grid: NavigationGrid = navigation_grid();
  let find = |x: f32, y: f32, z: f32, reach: f32| -> Vec<u32> {
    grid
      .find_below(Vec3::new(x, y, z), reach)
      .into_iter()
      .map(|floor| floor.level_vertex)
      .collect()
  };

  // Over the upper of two floors, under it, and too high over either.
  assert_eq!(find(0.0, 3.5, 1.0, 0.5), [2]);
  assert_eq!(find(0.0, 2.9, 1.0, 0.5), [1]);
  assert!(find(0.0, 7.5, 1.0, 0.5).is_empty());

  let around: Vec<u32> = find(2.0, 1.0, 0.0, 2.5);

  assert_eq!(around.first(), Some(&4), "under it: {around:?}");
  assert!(around.len() > 1, "{around:?}");
}
