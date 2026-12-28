use xray_spawn::ClsId;
use xrf_game_objects::{ObjectId, ObjectPlace, TeleportCause};
use xrf_math::glam::Vec3;

use crate::goal::move_goal::MoveGoal;
use crate::goal::move_source::MoveSource;
use crate::goal::move_status::MoveStatus;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::path::leg_request::LegRequest;
use crate::path::path_follower::PathFollower;
use crate::planning::path_context::PathContext;
use crate::planning::path_planner::PathPlanner;
use crate::planning::path_planner_stats::PathPlannerStats;
use crate::planning::path_request::PathRequest;
use crate::tests::fixtures::{LEVEL, World, create, create_field, drawn_grid, goal_on};

fn dog(world: &mut World, position: Vec3) -> ObjectId {
  create(&mut world.objects, "dog", ClsId::SmDogS, position, LEVEL)
}

fn list_waiting(world: &World, dogs: &[ObjectId]) -> Vec<ObjectId> {
  dogs
    .iter()
    .copied()
    .filter(|id| {
      world
        .stores
        .paths
        .get(*id)
        .is_some_and(|path| path.leg_request.is_some())
    })
    .collect()
}

/// A search from one side of the hall to the other expands most of its nodes.
fn create_crowd(count: usize) -> (World, Vec<PathRequest>) {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 96, 60, |column, row| {
    (column != 40 || row > 57).then_some(0)
  });
  let goal: MoveGoal = goal_on(&grid, Vec3::new(60.0, 0.0, 2.0), 1.0);
  let mut world: World = World::on(grid);
  let requests: Vec<PathRequest> = (0..count)
    .map(|index| PathRequest {
      id: dog(&mut world, Vec3::new(20.0, 0.0, 2.0 + index as f32)),
      source: MoveSource::Patrol,
      goal,
    })
    .collect();

  (world, requests)
}

#[test]
fn searches_a_budget_of_nodes_a_tick_and_everybody_in_the_end() {
  let (mut world, requests) = create_crowd(12);
  let ids: Vec<ObjectId> = requests.iter().map(|request| request.id).collect();
  let mut waiting: Vec<ObjectId> = ids.clone();
  let mut ticks: usize = 0;

  while !waiting.is_empty() {
    world.plan(&requests);
    world.time.tick += 1;
    ticks += 1;

    let left: Vec<ObjectId> = list_waiting(&world, &ids);
    let PathPlannerStats {
      searches,
      expanded,
      waiting: unsearched,
    } = world.path_stats;

    assert_eq!((searches, unsearched), (waiting.len() - left.len(), left.len()));
    assert!(
      left.is_empty() || expanded >= PathPlanner::SEARCH_BUDGET,
      "{expanded} expanded"
    );
    assert!(left.len() < waiting.len(), "at least one a tick");
    assert!(waiting.ends_with(&left), "the lowest ids first among as long waiting");
    waiting = left;
  }

  assert!(ticks > 2, "{ticks} ticks");
  assert!(ids.iter().all(|id| {
    world
      .stores
      .paths
      .get(*id)
      .is_some_and(|path| path.status == MoveStatus::Moving)
  }));
}

#[test]
fn searches_a_stronger_source_first_then_the_longest_waiting() {
  let (mut world, mut requests) = create_crowd(12);
  let ids: Vec<ObjectId> = requests.iter().map(|request| request.id).collect();

  world.plan(&requests);

  let mut waiting: Vec<ObjectId> = list_waiting(&world, &ids);
  let (strong, old): (ObjectId, ObjectId) = (waiting[waiting.len() - 1], waiting[waiting.len() - 2]);

  requests
    .iter_mut()
    .filter(|request| request.id == strong)
    .for_each(|request| request.source = MoveSource::Formation);
  world.time.tick = 1;

  for id in &waiting {
    let mut path = world.stores.paths.get_mut(*id, 0).expect("a path");

    path.leg_request = Some(LegRequest {
      since: u64::from(*id != old),
      is_restart: true,
    });
  }

  let mut searched: Vec<ObjectId> = Vec::new();

  while !waiting.is_empty() {
    world.plan(&requests);

    let left: Vec<ObjectId> = list_waiting(&world, &ids);

    searched.extend(waiting.iter().filter(|id| !left.contains(id)));

    if searched.contains(&old) {
      assert!(searched.contains(&strong));
    }

    if searched.iter().any(|id| *id != strong && *id != old) {
      assert!(searched.contains(&strong) && searched.contains(&old));
    }

    waiting = left;
  }
}

#[test]
fn stops_beside_whoever_stands_on_its_goal_and_goes_on_once_they_leave() {
  let grid: NavigationGrid = drawn_grid(&["..........", "..........", ".........."]);
  let goal: MoveGoal = goal_on(&grid, Vec3::new(8.0, 0.0, 1.0), 1.0);
  let mut world: World = World::on(grid);
  let standing: ObjectId = dog(&mut world, goal.position);
  let walking: ObjectId = dog(&mut world, Vec3::new(1.0, 0.0, 1.0));
  let status = |world: &World| world.stores.paths.get(walking).map(|path| path.status);

  for _ in 0..1_500 {
    world.send(walking, goal);
  }

  let gap: f32 = world.get_position(walking).distance(goal.position);

  assert_eq!(status(&world), Some(MoveStatus::Reached));
  assert!((0.65..=1.1).contains(&gap), "{gap} m off");

  let place: ObjectPlace = world.objects.get_place(standing).expect("a place");

  world.objects.teleport_to(
    standing,
    ObjectPlace {
      position: Vec3::new(0.0, 0.0, 2.0),
      level_vertex: None,
      ..place
    },
    TeleportCause::Pose,
  );

  for _ in 0..500 {
    world.send(walking, goal);
  }

  assert_eq!(status(&world), Some(MoveStatus::Reached));
  assert!(world.get_position(walking).distance(goal.position) < 0.01);
}

#[test]
fn takes_a_way_again_from_where_its_creature_was_put() {
  let grid: NavigationGrid = drawn_grid(&["....#....", "....#....", "....#....", "........."]);
  let goal: MoveGoal = goal_on(&grid, Vec3::new(8.0, 0.0, 0.0), 1.0);
  let mut world: World = World::on(grid);
  let id: ObjectId = dog(&mut world, Vec3::new(6.0, 0.0, 2.0));

  world.send(id, goal);

  let place: ObjectPlace = world.objects.get_place(id).expect("a place");

  world.objects.teleport_to(
    id,
    ObjectPlace {
      position: Vec3::ZERO,
      level_vertex: None,
      ..place
    },
    TeleportCause::Pose,
  );

  for _ in 0..3_000 {
    world.send(id, goal);
  }

  assert!(world.get_position(id).distance(goal.position) < 0.01);
}

#[test]
fn fails_everybody_on_a_level_without_a_grid() {
  let (mut world, requests) = create_crowd(1);
  let PathRequest { id, goal, .. } = requests[0];

  PathPlanner::step(
    &world.time,
    PathContext {
      requests: &requests,
      crowd: &world.crowd,
      paths: &mut world.stores.paths,
      objects: &world.objects,
      navigation_grid: None,
    },
  );

  assert_eq!(world.stores.paths.get(id), Some(&PathFollower::failed(goal)));
}

/// Sums the planning of `count` dogs that each walk 50 m round walls in a lane of their own.
fn sum_walks(count: u16) -> PathPlannerStats {
  let grid: NavigationGrid = create_field(Vec3::ZERO, 60, count * 8, |column, row| {
    (column % 16 != 15 || row % 8 == column / 16 * 2).then_some(0)
  });
  let mut world: World = World::on(grid);
  let walkers: Vec<(ObjectId, MoveGoal)> = (0..count)
    .map(|index| {
      let along: f32 = f32::from(index * 8 + 4);
      let goal: MoveGoal = goal_on(&world.grid, Vec3::new(54.0, 0.0, along), 3.0);

      (dog(&mut world, Vec3::new(4.0, 0.0, along)), goal)
    })
    .collect();
  let mut sum: PathPlannerStats = PathPlannerStats::default();

  for _ in 0..2_500 {
    world.step_sent(&walkers);
    sum.searches += world.path_stats.searches;
    sum.expanded += world.path_stats.expanded;
    sum.waiting += world.path_stats.waiting;
  }

  assert!(
    walkers
      .iter()
      .all(|(id, goal)| world.stores.get_status(*id, goal) == Some(MoveStatus::Reached))
  );

  sum
}

#[test]
fn searches_as_much_for_each_walker_however_many_walk() {
  let (few, many): (PathPlannerStats, PathPlannerStats) = (sum_walks(4), sum_walks(16));

  assert!((4..=4 * 2).contains(&few.searches), "{few:?}");
  assert!(few.expanded <= 4 * 250, "{few:?}");
  // Four times as many walk.
  assert!(many.searches <= few.searches * 5, "{many:?} after {few:?}");
  assert!(many.expanded <= few.expanded * 5, "{many:?} after {few:?}");
  assert_eq!(many.waiting, 0);
}
