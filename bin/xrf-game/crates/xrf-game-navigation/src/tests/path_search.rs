use xrf_collections::HashSet;
use xrf_math::glam::Vec3;

use crate::navigation::navigation_filter::NavigationFilter;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::path::path_leg::PathLeg;
use crate::path::path_turn::PathTurn;
use crate::search::path_search::PathSearch;
use crate::tests::fixtures::{create_field, drawn_grid};

fn at(grid: &NavigationGrid, x: f32, z: f32) -> NavigationLocation {
  grid.project_point(Vec3::new(x, 0.0, z), None).expect("ground")
}

fn list_turns(grid: &NavigationGrid, leg: &PathLeg) -> Vec<NavigationLocation> {
  leg
    .turns
    .iter()
    .map(|PathTurn { level_vertex }| grid.get_node_location(*level_vertex).expect("a node"))
    .collect()
}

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

fn filter_of<'a>(grid: &'a NavigationGrid, radius: f32, occupied: &'a HashSet<u32>) -> NavigationFilter<'a> {
  NavigationFilter { grid, occupied, radius }
}

#[test]
fn turns_only_where_a_wall_makes_it() {
  let grid: NavigationGrid = drawn_grid(&[
    "...#...", //
    "...#...", "...#...", ".......",
  ]);
  let (from, goal): (NavigationLocation, NavigationLocation) = (at(&grid, 0.0, 0.0), at(&grid, 6.0, 0.0));
  let mut search: PathSearch<'_> = PathSearch::new(&grid);
  let leg: PathLeg = search
    .find_leg(from, goal, filter_of(&grid, 0.35, &HashSet::default()))
    .expect("a way");

  assert!(leg.is_last);
  assert!((1..=2).contains(&leg.turns.len()), "{:?}", list_turns(&grid, &leg));
  assert_walked(&grid, from, &leg, goal);
  assert!(search.get_expanded() > 0);

  let open: PathLeg = search
    .find_leg(from, at(&grid, 2.0, 3.0), filter_of(&grid, 0.35, &HashSet::default()))
    .expect("a way");

  assert_eq!((open.turns.len(), open.is_last), (0, true));
}

#[test]
fn finds_no_way_past_a_wall_without_a_gap_and_searches_nothing_for_it() {
  let grid: NavigationGrid = drawn_grid(&["..#..", "..#.."]);
  let mut search: PathSearch<'_> = PathSearch::new(&grid);

  assert_eq!(
    search.find_leg(
      at(&grid, 0.0, 0.0),
      at(&grid, 4.0, 0.0),
      filter_of(&grid, 0.35, &HashSet::default())
    ),
    None
  );
  assert_eq!(search.get_expanded(), 0);
}

#[test]
fn leads_a_long_way_a_leg_at_a_time() {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 250, 4, |_, _| Some(0));
  let goal: NavigationLocation = at(&grid, 249.0, 0.0);
  let mut search: PathSearch<'_> = PathSearch::new(&grid);
  let mut from: NavigationLocation = at(&grid, 0.0, 0.0);
  let mut legs: usize = 0;

  loop {
    let leg: PathLeg = search
      .find_leg(from, goal, filter_of(&grid, 0.35, &HashSet::default()))
      .expect("a way");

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

#[test]
fn keeps_a_large_body_off_walls_where_there_is_room_and_lets_it_through_where_there_is_none() {
  let grid: NavigationGrid = drawn_grid(&[
    ".........",
    ".........",
    ".........",
    "....#....",
    "....#....",
    "....#....",
    "....#....",
  ]);
  let (from, goal): (NavigationLocation, NavigationLocation) = (at(&grid, 2.0, 5.0), at(&grid, 6.0, 5.0));
  let occupied: HashSet<u32> = HashSet::default();
  let mut search: PathSearch<'_> = PathSearch::new(&grid);
  let mut count_beside_walls = |radius: f32| -> usize {
    let leg: PathLeg = search
      .find_leg(from, goal, filter_of(&grid, radius, &occupied))
      .expect("a way");
    let points: Vec<NavigationLocation> = leg
      .turns
      .iter()
      .filter_map(|turn| grid.get_node_location(turn.level_vertex))
      .chain([goal])
      .collect();
    let mut count: usize = 0;
    let mut stood: NavigationLocation = from;

    for next in points {
      grid.walk(stood.position, Some(stood.level_vertex), next.position, |node| {
        count += usize::from(grid.get_links(node).contains(&None));
      });
      stood = next;
    }

    count
  };

  assert!(count_beside_walls(0.35) > 0, "a small body cuts the corner");
  assert_eq!(count_beside_walls(0.6), 0);

  let passage: NavigationGrid = drawn_grid(&["...###...", ".........", "...###..."]);

  assert!(
    PathSearch::new(&passage)
      .find_leg(
        at(&passage, 1.0, 1.0),
        at(&passage, 7.0, 1.0),
        filter_of(&passage, 0.6, &occupied)
      )
      .is_some()
  );
}

#[test]
fn leads_round_somebody_standing_in_the_open() {
  let grid: NavigationGrid = drawn_grid(&[".........", ".........", ".........", ".........", "........."]);
  let occupied: HashSet<u32> = [at(&grid, 4.0, 2.0).level_vertex].into_iter().collect();
  let filter: NavigationFilter<'_> = filter_of(&grid, 0.35, &occupied);
  let (from, goal): (NavigationLocation, NavigationLocation) = (at(&grid, 0.0, 2.0), at(&grid, 8.0, 2.0));
  let leg: PathLeg = PathSearch::new(&grid).find_leg(from, goal, filter).expect("a way");
  let mut stood: NavigationLocation = from;

  assert!(!leg.turns.is_empty());

  for turn in &leg.turns {
    let next: NavigationLocation = grid.get_node_location(turn.level_vertex).expect("a node");

    assert_eq!(filter.measure_walk(stood, next), Some(0));
    stood = next;
  }

  assert_eq!(filter.measure_walk(stood, goal), Some(0));
}

/// Counts what a 90 m trip round walls expands on a map `side` metres a side.
fn count_expanded(side: u16) -> usize {
  let grid: NavigationGrid = create_field(Vec3::ZERO, side, side, |column, row| {
    (column % 24 != 23 || row % 48 < 4).then_some(0)
  });
  let goal: NavigationLocation = at(&grid, 100.0, 70.0);
  let occupied: HashSet<u32> = HashSet::default();
  let mut search: PathSearch<'_> = PathSearch::new(&grid);
  let mut from: NavigationLocation = at(&grid, 10.0, 70.0);

  loop {
    let leg: PathLeg = search
      .find_leg(from, goal, filter_of(&grid, 0.35, &occupied))
      .expect("a way");

    if leg.is_last {
      return search.get_expanded();
    }

    from = *list_turns(&grid, &leg).last().expect("a turn");
  }
}

#[test]
fn expands_as_much_for_a_trip_on_a_map_nine_times_as_large() {
  let (small, large): (usize, usize) = (count_expanded(160), count_expanded(480));

  assert!((1..1_500).contains(&small), "{small} nodes and regions");
  assert_eq!(large, small, "the ground past the trip is never searched");
}
