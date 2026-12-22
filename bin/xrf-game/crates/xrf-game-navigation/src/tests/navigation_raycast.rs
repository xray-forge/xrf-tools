use xrf_math::glam::{Vec3, Vec3Swizzles};

use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::navigation::navigation_raycast::NavigationRaycast;
use crate::tests::fixtures::{navigation_grid, square_grid};

/// Walks `grid` straight from `from` to `to`.
fn raycast(grid: &NavigationGrid, from: Vec3, to: Vec3) -> NavigationRaycast {
  grid
    .raycast(from, None, to)
    .unwrap_or_else(|| panic!("no ground under {from}"))
}

/// Asserts the walk from `from` to `to` over `grid` gets there, onto `node` at `height`.
fn assert_clear(grid: &NavigationGrid, from: Vec3, to: Vec3, node: u32, height: f32) {
  let walk: NavigationRaycast = raycast(grid, from, to);

  assert!(!walk.is_blocked, "from {from} to {to}");
  assert_eq!(walk.location.level_vertex, node, "from {from} to {to}");
  assert_eq!(walk.location.position.xz(), to.xz());
  assert!((walk.location.position.y - height).abs() < 1e-4, "{:?}", walk.location);
}

#[test]
fn walks_over_linked_cells_onto_the_ground_of_the_last() {
  let grid: NavigationGrid = navigation_grid();

  assert_clear(&grid, Vec3::ZERO, Vec3::new(0.2, 5.0, 0.1), 0, 0.0);
  assert_clear(&grid, Vec3::ZERO, Vec3::new(1.2, 5.0, 0.0), 3, 0.6);
  assert_clear(&grid, Vec3::ZERO, Vec3::new(2.4, 5.0, 0.0), 4, 1.0);
  assert_clear(&grid, Vec3::new(2.4, 1.0, 0.0), Vec3::ZERO, 0, 0.0);
}

#[test]
fn stops_inside_the_last_cell_where_no_link_leads_on() {
  let grid: NavigationGrid = navigation_grid();

  // An empty cell, the map's edge, and a floor linked to nothing, each asked for from half a cell away.
  for (from, to, node) in [
    (Vec3::new(2.0, 1.0, 0.0), Vec3::new(3.0, 1.0, 0.0), 4),
    (Vec3::ZERO, Vec3::new(-40.0, 0.0, 0.0), 0),
    (Vec3::new(0.0, 3.2, 1.0), Vec3::new(0.0, 3.2, 0.0), 2),
  ] {
    let walk: NavigationRaycast = raycast(&grid, from, to);
    let stood: NavigationLocation = walk.location;
    let gone: f32 = stood.position.xz().distance(from.xz());

    assert!(walk.is_blocked, "from {from} to {to}");
    assert_eq!(stood.level_vertex, node);
    assert!((gone - 0.49).abs() < 1e-4, "{gone} m from {from} to {to}");
    // Asked again from there it stands still, on the same node.
    assert_eq!(grid.raycast(stood.position, Some(node), to), Some(walk));
  }
}

#[test]
fn crosses_a_link_whatever_its_height() {
  let grid: NavigationGrid = square_grid([[0, 1_500, 0], [0; 3], [0; 3]]);

  assert_clear(&grid, Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), 1, 1.5);
  assert_clear(&grid, Vec3::ZERO, Vec3::new(0.0, 0.0, 2.0), 2, 0.0);
}

#[test]
fn crosses_a_corner_only_where_the_links_lead_both_ways_round_it() {
  let open: NavigationGrid = square_grid([[0; 3]; 3]);
  let missing: NavigationGrid = navigation_grid();

  // Centre to centre, each exactly through the corners between.
  assert_clear(&open, Vec3::ZERO, Vec3::new(2.0, 0.0, 2.0), 8, 0.0);
  assert_clear(&open, Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 2.0), 2, 0.0);

  // Cell (1, 1) holds no node: through the corner is refused, round it by the cell that links is not.
  assert!(raycast(&missing, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)).is_blocked);
  assert_clear(&missing, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, -0.4), 3, 0.5);
}

#[test]
fn starts_nowhere_off_the_grid_or_over_an_empty_cell() {
  let grid: NavigationGrid = navigation_grid();

  assert_eq!(grid.raycast(Vec3::new(3.0, 0.0, 0.0), Some(4), Vec3::ZERO), None);
  assert_eq!(grid.raycast(Vec3::new(9.0, 0.0, -9.0), Some(4), Vec3::ZERO), None);
}
