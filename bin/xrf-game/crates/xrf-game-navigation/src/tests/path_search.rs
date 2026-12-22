use xrf_math::glam::Vec3;

use crate::navigation::navigation_filter::NavigationFilter;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::path::path_leg::PathLeg;
use crate::path::path_turn::PathTurn;
use crate::search::path_search::PathSearch;
use crate::tests::fixtures::{create_field, drawn_grid};

/// Returns the ground of `grid` at `x`, `z`.
fn at(grid: &NavigationGrid, x: f32, z: f32) -> NavigationLocation {
  grid.project_point(Vec3::new(x, 0.0, z), None).expect("ground")
}

/// Returns where `leg` turns, in order.
fn list_turns(grid: &NavigationGrid, leg: &PathLeg) -> Vec<NavigationLocation> {
  leg
    .turns
    .iter()
    .map(|PathTurn { level_vertex }| grid.get_node_location(*level_vertex).expect("a node"))
    .collect()
}

/// Asserts that every stretch from `from` over `leg`'s turns, and on to `goal` where it ends there, is walked straight.
fn assert_walked(grid: &NavigationGrid, from: NavigationLocation, leg: &PathLeg, goal: NavigationLocation) {
  let mut stood: NavigationLocation = from;

  for next in list_turns(grid, leg).into_iter().chain(leg.is_last.then_some(goal)) {
    assert!(
      grid.is_way_clear(stood, next),
      "from {} to {}",
      stood.position,
      next.position
    );
    stood = next;
  }
}

#[test]
fn turns_only_where_a_wall_makes_it() {
  let grid: NavigationGrid = drawn_grid(&[
    "...#...", //
    "...#...", "...#...", ".......",
  ]);
  let (from, goal): (NavigationLocation, NavigationLocation) = (at(&grid, 0.0, 0.0), at(&grid, 6.0, 0.0));
  let mut search: PathSearch<'_> = PathSearch::new(&grid);
  let leg: PathLeg = search.find_leg(from, goal, NavigationFilter).expect("a way");

  assert!(leg.is_last);
  assert!((1..=2).contains(&leg.turns.len()), "{:?}", list_turns(&grid, &leg));
  assert_walked(&grid, from, &leg, goal);
  assert!(search.get_expanded() > 0);

  // In sight, it does not turn at all.
  let open: PathLeg = search
    .find_leg(from, at(&grid, 2.0, 3.0), NavigationFilter)
    .expect("a way");

  assert_eq!((open.turns.len(), open.is_last), (0, true));
}

#[test]
fn finds_no_way_past_a_wall_without_a_gap_and_searches_nothing_for_it() {
  let grid: NavigationGrid = drawn_grid(&["..#..", "..#.."]);
  let mut search: PathSearch<'_> = PathSearch::new(&grid);

  assert_eq!(
    search.find_leg(at(&grid, 0.0, 0.0), at(&grid, 4.0, 0.0), NavigationFilter),
    None
  );
  assert_eq!(search.get_expanded(), 0);
}

/// A long way is found a few regions at a time, however long it is.
#[test]
fn leads_a_long_way_a_leg_at_a_time() {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 250, 4, |_, _| Some(0));
  let goal: NavigationLocation = at(&grid, 249.0, 0.0);
  let mut search: PathSearch<'_> = PathSearch::new(&grid);
  let mut from: NavigationLocation = at(&grid, 0.0, 0.0);
  let mut legs: usize = 0;

  loop {
    let leg: PathLeg = search.find_leg(from, goal, NavigationFilter).expect("a way");

    assert_walked(&grid, from, &leg, goal);
    legs += 1;

    if leg.is_last {
      break;
    }

    let end: NavigationLocation = *list_turns(&grid, &leg)
      .last()
      .expect("a leg that ends short of the goal turns");

    assert_eq!(
      end.position.x,
      from.position.x.max(-1.0).div_euclid(32.0) * 32.0 + 96.0,
      "the third block on"
    );
    from = end;
  }

  assert_eq!(legs, 3);
}
