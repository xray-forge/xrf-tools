use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_math::glam::{Vec3, Vec3Swizzles};
use xrf_spawn::ClsId;

use crate::goal::move_goal::MoveGoal;
use crate::goal::move_status::MoveStatus;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::path::path_follower::PathFollower;
use crate::tests::fixtures::{LEVEL, World, create, create_field, drawn_grid, goal_on, navigation_grid};

/// Speed a test dog gains or loses in a tick of ten milliseconds, at the 2.5 m/s2 of its section.
const CHANGE: f32 = 0.025;

/// Speed a test dog walks at.
const WALK: f32 = 1.45;

/// Speed a test dog runs at.
const RUN: f32 = 6.5;

/// A dog's walk over a grid to one goal.
struct Walk {
  world: World,
  dog: ObjectId,
  goal: MoveGoal,
  /// Its place after each tick.
  places: Vec<ObjectPlace>,
  /// The speed asked of its body each tick.
  speeds: Vec<f32>,
}

impl Walk {
  fn new(grid: NavigationGrid, start: Vec3, goal: MoveGoal) -> Self {
    let mut world: World = World::on(grid);
    let dog: ObjectId = create(&mut world.objects, "dog", ClsId::SmDogS, start, LEVEL);

    Self {
      world,
      dog,
      goal,
      places: Vec::new(),
      speeds: Vec::new(),
    }
  }

  /// Walks for `ticks`.
  fn run(&mut self, ticks: usize) {
    for _ in 0..ticks {
      self.speeds.push(self.world.send(self.dog, self.goal).velocity.length());
      self
        .places
        .push(self.world.objects.get_place(self.dog).expect("a place"));
    }
  }

  /// Walks until it reached its goal or failed, failing the test after a minute.
  fn finish(&mut self) -> MoveStatus {
    for _ in 0..6_000 {
      self.run(1);

      if self.path().status != MoveStatus::Moving {
        return self.path().status;
      }
    }

    panic!("still at {} after a minute", self.position());
  }

  fn path(&self) -> &PathFollower {
    self.world.stores.paths.get(self.dog).expect("a path")
  }

  fn position(&self) -> Vec3 {
    self.places.last().expect("a tick walked").position
  }
}

#[test]
fn speeds_up_to_its_goals_speed_and_brakes_to_stand_on_it() {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 12, 3, |_, _| Some(0));
  let goal: MoveGoal = goal_on(&grid, Vec3::new(10.0, 0.0, 1.0), 3.0);
  let mut walk: Walk = Walk::new(grid, Vec3::Z, goal);

  assert_eq!(walk.finish(), MoveStatus::Reached);
  walk.run(200);

  assert!((walk.speeds[0] - CHANGE).abs() < 1e-5, "{}", walk.speeds[0]);
  assert!((walk.speeds[99] - 100.0 * CHANGE).abs() < 1e-3, "{}", walk.speeds[99]);
  assert!(walk.speeds.iter().all(|speed| *speed <= 3.0 + 1e-4));
  assert!(walk.speeds.iter().any(|speed| *speed > 2.99), "at full speed between");
  assert!(walk.position().distance(goal.position) <= 0.002, "{}", walk.position());
  assert_eq!(walk.speeds.last(), Some(&0.0));

  for (tick, pair) in walk.speeds.windows(2).enumerate() {
    assert!(
      pair[1] - pair[0] <= CHANGE + 1e-4,
      "sped up by {} at {tick}",
      pair[1] - pair[0]
    );
    // The last steps are cut to what is left.
    assert!(
      pair[0] - pair[1] <= CHANGE * 1.5 || pair[0] < 0.3,
      "braked by {} at {tick}",
      pair[0] - pair[1]
    );
  }
}

#[test]
fn runs_through_a_goal_it_does_not_stop_at() {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 12, 3, |_, _| Some(0));
  let goal: MoveGoal = MoveGoal {
    is_stop: false,
    ..goal_on(&grid, Vec3::new(10.0, 0.0, 1.0), 3.0)
  };
  let mut walk: Walk = Walk::new(grid, Vec3::Z, goal);

  assert_eq!(walk.finish(), MoveStatus::Reached);
  assert!(walk.speeds.last().is_some_and(|speed| *speed > 2.99));
}

#[test]
fn goes_round_a_wall_walking_through_its_sharp_bend() {
  let grid: NavigationGrid = drawn_grid(&[
    "..........", //
    "..........",
    "..........",
    "..........",
    "########..",
    "..........",
    "..........",
    "..........",
    "..........",
  ]);
  let goal: MoveGoal = goal_on(&grid, Vec3::new(0.0, 0.0, 7.0), RUN);
  let mut walk: Walk = Walk::new(grid, Vec3::new(0.0, 0.0, 1.0), goal);

  assert_eq!(walk.finish(), MoveStatus::Reached);
  assert!(walk.speeds.iter().any(|speed| *speed > 3.0), "ran along the wall");

  // Slowest between its run along the wall and its passing the wall's end.
  let past: usize = walk
    .places
    .iter()
    .position(|place| place.position.z > 5.0)
    .expect("past the wall");
  let slowest: f32 = walk.speeds[..past]
    .iter()
    .skip_while(|speed| **speed <= 3.0)
    .copied()
    .fold(f32::INFINITY, f32::min);

  assert!((slowest - WALK).abs() < 0.1, "{slowest} m/s at the bend");
  assert!(
    walk
      .places
      .iter()
      .all(|place| place.position.x > 7.4 || (place.position.z - 4.0).abs() > 0.49),
    "through the wall"
  );
}

#[test]
fn follows_the_plane_of_a_slope_from_node_to_node() {
  let grid: NavigationGrid = navigation_grid();
  let goal: MoveGoal = goal_on(&grid, Vec3::new(2.0, 3.0, 0.0), 1.0);
  let mut walk: Walk = Walk::new(grid, Vec3::ZERO, goal);
  // By the cell a point rounds into, as the grid finds it.
  let ground = |x: f32| match (x + 0.5).floor() as i32 {
    0 => 0.0,
    1 => 0.5 + 0.5 * (x - 1.0),
    _ => 1.0,
  };

  walk.run(400);

  for place in &walk.places {
    assert!(
      (place.position.y - ground(place.position.x)).abs() < 1e-4,
      "{} off the ground",
      place.position
    );
  }

  assert!(walk.position().xz().abs_diff_eq(goal.position.xz(), 2e-3));
  assert_eq!(walk.places.last().and_then(|place| place.level_vertex), Some(4));
  assert_eq!(walk.path().status, MoveStatus::Reached);
}

#[test]
fn goes_to_the_nearest_ground_to_a_goal_off_the_map() {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 5, 3, |_, _| Some(0));
  let goal: MoveGoal = MoveGoal {
    level_vertex: None,
    ..goal_on(&grid, Vec3::new(8.0, 0.0, 1.0), 1.0)
  };
  let mut walk: Walk = Walk::new(grid, Vec3::Z, goal);

  assert_eq!(walk.finish(), MoveStatus::Reached);
  walk.run(50);
  assert!((walk.position().x - 4.5).abs() < 0.02, "{}", walk.position());
}

#[test]
fn fails_at_once_where_no_way_leads_and_off_the_map() {
  let grid: NavigationGrid = drawn_grid(&["..#..", "..#.."]);
  let goal: MoveGoal = goal_on(&grid, Vec3::new(4.0, 0.0, 0.0), 1.0);
  let mut parted: Walk = Walk::new(grid.clone(), Vec3::ZERO, goal);
  let mut off: Walk = Walk::new(grid, Vec3::new(50.0, 0.0, 50.0), goal);

  for walk in [&mut parted, &mut off] {
    walk.run(20);
    assert_eq!(walk.path(), &PathFollower::failed(goal));
    assert!(walk.speeds.iter().all(|speed| *speed == 0.0));
  }
}

/// A goal that follows somebody moves every tick: a way is searched again only once it moved far for what is left.
#[test]
fn keeps_its_way_to_a_goal_that_moved_little_and_walks_it_while_another_is_searched() {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 60, 20, |column, row| {
    (column != 30 || row > 15).then_some(0)
  });
  let goal: MoveGoal = goal_on(&grid, Vec3::new(50.0, 0.0, 2.0), 3.0);
  let nearby: MoveGoal = goal_on(&grid, Vec3::new(50.0, 0.0, 4.0), 3.0);
  let far: MoveGoal = goal_on(&grid, Vec3::new(50.0, 0.0, 18.0), 3.0);
  let mut walk: Walk = Walk::new(grid, Vec3::new(2.0, 0.0, 2.0), goal);

  walk.run(1);
  let searched: PathFollower = walk.path().clone();

  assert!(!searched.turns.is_empty());
  assert_eq!(searched.leg_request, None);

  walk.goal = nearby;
  walk.run(1);

  assert_eq!(walk.path().goal, nearby);
  assert_eq!(walk.path().turns, searched.turns);
  assert_eq!(walk.path().searched_position, goal.position, "not searched again");

  walk.goal = far;
  walk.run(1);

  assert_eq!(walk.path().searched_position, far.position);
  assert!(walk.speeds[2] > walk.speeds[1], "never stood");
  assert_eq!(walk.finish(), MoveStatus::Reached);
  assert!(walk.position().distance(far.position) <= 0.1);
}

/// A way of more turns than a path keeps is walked to its end.
#[test]
fn keeps_no_more_turns_than_its_most_and_still_arrives() {
  // Walls across the way at every other column, open by turns at either end.
  let grid: NavigationGrid = create_field(Vec3::ZERO, 31, 7, |column, row| {
    let gap: u32 = if column % 4 == 1 { 0 } else { 6 };

    (column % 2 == 0 || row == gap).then_some(0)
  });
  let goal: MoveGoal = goal_on(&grid, Vec3::new(30.0, 0.0, 3.0), WALK);
  let mut walk: Walk = Walk::new(grid, Vec3::new(0.0, 0.0, 3.0), goal);
  let mut most: usize = 0;

  for _ in 0..20_000 {
    walk.run(1);
    most = most.max(walk.path().turns.len());

    if walk.path().status != MoveStatus::Moving {
      break;
    }
  }

  assert_eq!(walk.path().status, MoveStatus::Reached, "at {}", walk.position());
  assert_eq!(most, PathFollower::MOST_TURNS);
}

#[test]
fn walks_the_same_bits_twice() {
  let bits = || -> Vec<[u32; 4]> {
    let grid: NavigationGrid = drawn_grid(&["....#....", "....#....", "....#....", "........."]);
    let goal: MoveGoal = goal_on(&grid, Vec3::new(8.0, 0.0, 0.3), RUN);
    let mut walk: Walk = Walk::new(grid, Vec3::new(0.0, 0.0, 0.3), goal);

    walk.run(600);
    walk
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
