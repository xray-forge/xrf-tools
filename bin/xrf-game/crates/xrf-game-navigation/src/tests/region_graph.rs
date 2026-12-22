use xrf_math::glam::Vec3;

use crate::navigation::navigation_grid::NavigationGrid;
use crate::region::region_graph::RegionGraph;
use crate::tests::fixtures::{NO_LINK, create_field, create_grid, drawn_grid, grid_node};

/// Returns the node of `grid` under `x`, `z`.
fn node(grid: &NavigationGrid, x: f32, z: f32) -> u32 {
  grid.find_node(Vec3::new(x, 0.0, z), None).expect("a node")
}

#[test]
fn groups_an_open_field_by_blocks_of_thirty_two_cells_linked_to_their_neighbours() {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 70, 40, |_, _| Some(0));
  let regions: &RegionGraph = grid.get_regions();
  let region = |x: f32, z: f32| regions.find_region(node(&grid, x, z)).expect("a region");

  assert_eq!(regions.get_count(), 6, "three blocks by two");
  assert_eq!(region(0.0, 0.0), region(31.0, 31.0));
  assert_ne!(region(31.0, 0.0), region(32.0, 0.0));

  let mut beside: Vec<u32> = regions.get_links(region(0.0, 0.0)).to_vec();
  let mut expected: Vec<u32> = vec![region(32.0, 0.0), region(0.0, 32.0)];

  beside.sort_unstable();
  expected.sort_unstable();
  assert_eq!(beside, expected);
  assert_eq!(regions.find_region(70 * 40), None, "past the nodes");
}

#[test]
fn parts_what_a_wall_parts_within_one_block() {
  let grid: NavigationGrid = drawn_grid(&["..#..", "..#..", "..#.."]);
  let (left, right): (u32, u32) = (node(&grid, 0.0, 0.0), node(&grid, 4.0, 0.0));

  assert_eq!(grid.get_region_count(), 2);
  assert!(grid.is_reachable(left, node(&grid, 1.0, 2.0)));
  assert!(!grid.is_reachable(left, right));
  assert!(!grid.is_reachable(right, left));
}

/// A drop is walked down and never up, so what lies past it is reached one way.
#[test]
fn reaches_down_a_drop_and_not_back_up_it() {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 9, 3, |column, _| {
    Some(match column {
      0..=2 => 6_000,
      3..=5 => 3_000,
      _ => 0,
    })
  });
  let (top, middle, bottom): (u32, u32, u32) = (node(&grid, 1.0, 1.0), node(&grid, 4.0, 1.0), node(&grid, 7.0, 1.0));

  assert_eq!(grid.get_region_count(), 3);

  for (from, to) in [(top, middle), (middle, bottom), (top, bottom)] {
    assert!(grid.is_reachable(from, to), "down from {from} to {to}");
    assert!(!grid.is_reachable(to, from), "up from {to} to {from}");
  }
}

/// Two floors share a block's cells and never a region, though a stair links them.
#[test]
fn keeps_two_floors_over_one_cell_in_regions_of_their_own() {
  // Cells 0, 1 and 2 along z: a floor over all three, and one under the first two joined to it at the third.
  let nodes = [
    grid_node(0, 0, [NO_LINK, 2, NO_LINK, NO_LINK]),
    grid_node(0, 3_000, [NO_LINK, 3, NO_LINK, NO_LINK]),
    grid_node(1, 0, [NO_LINK, 4, NO_LINK, 0]),
    grid_node(1, 3_000, [NO_LINK, 4, NO_LINK, 1]),
    grid_node(2, 1_500, [NO_LINK, NO_LINK, NO_LINK, 2]),
  ];
  let grid: NavigationGrid = create_grid(&nodes, Vec3::ZERO, 1, 3);
  let region = |node: u32| grid.get_regions().find_region(node).expect("a region");

  assert_eq!(region(0), region(2));
  assert_eq!(region(1), region(3));
  assert_ne!(region(0), region(1));
  assert!(grid.is_reachable(1, 0), "over the stair");
  assert!(!grid.is_reachable(0, 1), "the stair leads up to no node");
}
