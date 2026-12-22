use xrf_game_objects::ObjectPlace;
use xrf_math::glam::{Vec3, Vec3Swizzles};

use crate::navigation::move_goal::MoveGoal;
use crate::navigation::move_status::MoveStatus;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::path_follower::PathFollower;
use crate::tests::fixtures::{LEVEL, navigation_grid};

/// Seconds a test step takes.
const STEP: f32 = 0.01;

fn path_to(position: Vec3, speed: f32) -> PathFollower {
  PathFollower::new(MoveGoal {
    position,
    speed,
    acceptance_radius: MoveGoal::ACCEPTANCE_RADIUS,
  })
}

/// Place at `position` on the test level, its node not known.
fn place(position: Vec3) -> ObjectPlace {
  ObjectPlace {
    position,
    direction: Vec3::ZERO,
    level: Some(LEVEL),
    game_vertex: Some(0),
    level_vertex: None,
  }
}

/// A creature's walk along its path.
struct Walk {
  /// Its place after each step.
  places: Vec<ObjectPlace>,
  path: PathFollower,
}

/// Walks from `start` toward `goal` at a metre a second over the test navigation grid for `steps` steps, moved exactly
/// as its path asks.
fn walk(start: Vec3, goal: Vec3, steps: usize) -> Walk {
  let grid: NavigationGrid = navigation_grid();
  let mut path: PathFollower = path_to(goal, 1.0);
  let mut stood: ObjectPlace = place(start);
  let places: Vec<ObjectPlace> = (0..steps)
    .map(|_| {
      let velocity: Vec3 = path.step(&stood, Some(&grid), STEP);

      if let Some(walk) = grid.raycast(stood.position, stood.level_vertex, stood.position + velocity * STEP) {
        stood.position = walk.location.position;
        stood.level_vertex = Some(walk.location.level_vertex);
      }

      stood
    })
    .collect();

  Walk { places, path }
}

#[test]
fn asks_its_speed_toward_the_goal_in_the_plane_and_no_more_than_gets_there() {
  let grid: NavigationGrid = navigation_grid();
  let mut path: PathFollower = path_to(Vec3::new(1.2, 5.0, 0.0), 2.0);
  let away: Vec3 = path.step(&place(Vec3::ZERO), Some(&grid), STEP);

  assert!(away.abs_diff_eq(Vec3::new(2.0, 0.0, 0.0), 1e-6), "{away}");
  assert_eq!(path.status, MoveStatus::Moving);

  // A centimetre off, a step at its speed would go two.
  let near: Vec3 = path.step(&place(Vec3::new(1.19, 0.6, 0.0)), Some(&grid), STEP);

  assert!(near.abs_diff_eq(Vec3::new(1.0, 0.0, 0.0), 1e-3), "{near}");
}

#[test]
fn says_a_goal_reached_within_its_radius_whatever_its_height_and_walks_on_to_it() {
  let grid: NavigationGrid = navigation_grid();
  let mut path: PathFollower = path_to(Vec3::new(0.3, 2.0, 0.0), 1.0);

  path.step(&place(Vec3::new(0.19, 0.0, 0.0)), Some(&grid), STEP);
  assert_eq!(path.status, MoveStatus::Moving, "11 cm off");

  let velocity: Vec3 = path.step(&place(Vec3::new(0.21, 0.0, 0.0)), Some(&grid), STEP);

  assert_eq!(path.status, MoveStatus::Reached, "9 cm off");
  assert!(velocity.x > 0.0, "on to the goal itself");
  assert_eq!(
    path.step(&place(Vec3::new(0.3, 0.0, 0.0)), Some(&grid), STEP),
    Vec3::ZERO
  );
}

#[test]
fn follows_the_plane_of_a_slope_from_node_to_node() {
  let walked: Walk = walk(Vec3::ZERO, Vec3::new(2.0, 3.0, 0.0), 250);
  // By the cell a point rounds into, as the grid finds it.
  let ground = |x: f32| match (x + 0.5).floor() as i32 {
    0 => 0.0,
    1 => 0.5 + 0.5 * (x - 1.0),
    _ => 1.0,
  };

  for place in &walked.places {
    assert!(
      (place.position.y - ground(place.position.x)).abs() < 1e-4,
      "{} off the ground",
      place.position
    );
  }

  assert!((walked.places[99].position.x - 1.0).abs() < 1e-4);
  assert_eq!(walked.places[99].level_vertex, Some(3));
  assert!(
    walked.places[249]
      .position
      .xz()
      .abs_diff_eq(Vec3::new(2.0, 3.0, 0.0).xz(), 1e-3)
  );
  assert_eq!(walked.places[249].level_vertex, Some(4));
  assert_eq!(walked.path.status, MoveStatus::Reached);
}

#[test]
fn stands_at_the_last_linked_cell_and_fails_for_good() {
  // From the flat node at 1 m toward a goal over the empty cell from x 2.5 on.
  let mut walked: Walk = walk(Vec3::new(2.0, 1.0, 0.0), Vec3::new(3.0, 3.0, 0.0), 120);
  let stood: ObjectPlace = walked.places[119];

  assert!(
    stood.position.abs_diff_eq(Vec3::new(2.49, 1.0, 0.0), 1e-2),
    "{}",
    stood.position
  );
  assert_eq!(walked.places[60].position, stood.position, "still since it got there");
  assert_eq!(walked.path.status, MoveStatus::Failed);

  // Where the way would be open, it still asks nothing: its source answers a failure, not the path.
  let velocity: Vec3 = walked.path.step(&place(Vec3::ZERO), Some(&navigation_grid()), STEP);

  assert_eq!((velocity, walked.path.status), (Vec3::ZERO, MoveStatus::Failed));
}

#[test]
fn reaches_a_goal_just_past_the_grids_edge_and_fails_one_beyond_its_radius() {
  let start: Vec3 = Vec3::new(2.0, 1.0, 0.0);
  let get_status = |start: Vec3, x: f32| walk(start, Vec3::new(x, 1.0, 0.0), 200).path.status;

  // The cell ends at x 2.5; the radius is a tenth of a metre.
  assert_eq!(get_status(start, 2.55), MoveStatus::Reached);
  assert_eq!(get_status(start, 2.65), MoveStatus::Failed);
  // Off the grid, but already there.
  assert_eq!(get_status(Vec3::new(3.0, 1.0, 0.0), 3.0), MoveStatus::Reached);
}

#[test]
fn fails_off_the_grid_and_on_a_level_without_one() {
  let mut off: PathFollower = path_to(Vec3::ZERO, 1.0);
  let mut without: PathFollower = path_to(Vec3::X, 1.0);

  off.step(&place(Vec3::new(3.0, 1.0, 0.0)), Some(&navigation_grid()), STEP);
  without.step(&place(Vec3::ZERO), None, STEP);

  assert_eq!((off.status, without.status), (MoveStatus::Failed, MoveStatus::Failed));
}

#[test]
fn walks_the_same_bits_twice() {
  let bits = || -> Vec<[u32; 4]> {
    walk(Vec3::new(0.0, 0.0, 0.3), Vec3::new(3.0, 3.0, -0.2), 400)
      .places
      .iter()
      .map(|place| {
        [
          place.position.x.to_bits(),
          place.position.y.to_bits(),
          place.position.z.to_bits(),
          place.level_vertex.unwrap_or(u32::MAX),
        ]
      })
      .collect()
  };

  assert_eq!(bits(), bits());
}
