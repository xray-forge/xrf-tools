use std::collections::BTreeSet;
use std::sync::Arc;

use xrf_game_graph::{GamePatrol, GamePatrols};
use xrf_game_loop::LoopOutcome;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectTable};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};
use xrf_spawn::ClsId;

use crate::navigation::move_request::MoveRequest;
use crate::navigation::move_status::MoveStatus;
use crate::patrol::patrol_command::PatrolCommand;
use crate::patrol::patrol_error::PatrolError;
use crate::patrol::patrol_route::PatrolRoute;
use crate::patrol::patrol_route_type::PatrolRouteType;
use crate::patrol::patrol_routes::PatrolRoutes;
use crate::tests::fixtures::{LEVEL, POINT_VERTEX, World, create, patrols};

/// Returns test patrol `name`.
fn patrol(patrols: &GamePatrols, name: &str) -> GamePatrol {
  patrols.get(name).expect("a test patrol").clone()
}

/// Creates a route along `patrol` at `point`, come from `previous`.
fn route(point: u32, previous: Option<u32>, route_type: PatrolRouteType) -> PatrolRoute {
  PatrolRoute {
    patrol: Arc::from("test"),
    point,
    previous,
    route_type,
  }
}

/// Draws the next point of `route` on `patrol` for object `entity` at `tick` under `seed`.
fn draw(patrol: &GamePatrol, route: &PatrolRoute, seed: u64, entity: u64, tick: u64) -> Option<u32> {
  PatrolRoutes::pick_next(
    patrol,
    route,
    &mut RandomStream::new(
      seed,
      RandomAddress {
        domain: RandomAddress::domain("test"),
        entity,
        step: tick,
        ordinal: 0,
      },
    ),
  )
}

/// Steps `world` until `done` holds, failing after a minute of game.
fn step_until(world: &mut World, done: impl Fn(&World) -> bool) {
  for _ in 0..6_000 {
    if done(world) {
      return;
    }

    world.step();
  }

  panic!("not done within a minute");
}

#[test]
fn starts_at_the_patrols_nearest_point_by_straight_distance_walking_at_the_creatures_speed() {
  let mut world: World = World::new();
  let stalker: ObjectId = create(
    &mut world.objects,
    "stalker",
    ClsId::AiStlS,
    Vec3::new(9.0, 0.0, 1.0),
    LEVEL,
  );

  assert_eq!(
    world.follow(stalker, "loop", PatrolRouteType::Continue),
    LoopOutcome::Taken
  );
  assert_eq!(
    world.patrol_routes.get_routes().get(stalker),
    Some(&PatrolRoute {
      patrol: Arc::from("loop"),
      point: 1,
      previous: None,
      route_type: PatrolRouteType::Continue,
    })
  );
  assert_eq!(
    world.navigation.get_request(stalker),
    Some(&MoveRequest {
      goal: Vec3::new(10.0, 0.0, 0.0),
      level_vertex: POINT_VERTEX,
      speed: 1.1,
      acceptance_radius: 0.1,
    })
  );
  assert_eq!(
    PatrolRoutes::find_nearest(&patrol(&patrols(), "loop"), Vec3::new(4.0, 0.0, 6.0)),
    Some(3)
  );
  assert_eq!(
    PatrolRoutes::find_nearest(&patrol(&patrols(), "loop"), Vec3::new(5.0, 0.0, 0.0)),
    Some(0),
    "the first of two as near"
  );
  assert_eq!(
    PatrolRoutes::find_nearest(&patrol(&patrols(), "empty"), Vec3::ZERO),
    None
  );
}

#[test]
fn walks_on_to_the_next_point_once_within_ten_centimetres_of_one() {
  let mut world: World = World::new();
  let dog: ObjectId = create(
    &mut world.objects,
    "dog",
    ClsId::SmDogS,
    Vec3::new(1.0, 0.0, 0.0),
    LEVEL,
  );

  assert_eq!(world.follow(dog, "loop", PatrolRouteType::Continue), LoopOutcome::Taken);
  step_until(&mut world, |world| {
    world.patrol_routes.get_routes().get(dog).map(|route| route.point) == Some(1)
  });

  // Reached, the dog stood within the radius of the point it walked to, and walks on round the loop.
  assert!(world.get_position(dog).distance(Vec3::ZERO) <= MoveRequest::ACCEPTANCE_RADIUS);
  assert_eq!(
    world.patrol_routes.get_routes().get(dog).map(|route| route.previous),
    Some(Some(0))
  );
  assert_eq!(
    world.navigation.get_request(dog).map(|request| request.goal),
    Some(Vec3::new(10.0, 0.0, 0.0))
  );
  assert_eq!(
    world.navigation.get_request(dog).map(|request| request.speed),
    Some(1.45)
  );

  step_until(&mut world, |world| {
    world.patrol_routes.get_routes().get(dog).map(|route| route.point) == Some(2)
  });

  assert!(world.get_position(dog).distance(Vec3::new(10.0, 0.0, 0.0)) <= MoveRequest::ACCEPTANCE_RADIUS);

  // Half way up the slope to the next point, half way up its height.
  step_until(&mut world, |world| world.get_position(dog).z >= 5.0);

  let position: Vec3 = world.get_position(dog);

  assert!((position.y - position.z * 0.2).abs() < 1e-4, "{position}");
  // Turned from facing +x to its travel up the side, which runs along +z from within 10 cm of the corner.
  assert!(
    (world.objects.get_place(dog).expect("a place").direction.y - ObjectPlace::get_facing(Vec3::Z).y).abs() < 0.02,
    "facing its travel"
  );
}

#[test]
fn picks_a_fork_by_seed_the_same_for_the_same_seed_object_and_tick() {
  let fork: GamePatrol = patrol(&patrols(), "fork");
  let start: PatrolRoute = route(0, None, PatrolRouteType::Continue);
  let picked: BTreeSet<Option<u32>> = (0..64).map(|seed| draw(&fork, &start, seed, 3, 100)).collect();

  assert_eq!(
    picked,
    BTreeSet::from([Some(1), Some(2)]),
    "both ways are taken over seeds"
  );

  for seed in 0..64 {
    assert_eq!(draw(&fork, &start, seed, 3, 100), draw(&fork, &start, seed, 3, 100));
  }
}

#[test]
fn never_walks_straight_back_while_another_link_leads_on() {
  let line: GamePatrol = patrol(&patrols(), "line");

  for seed in 0..64 {
    assert_eq!(
      draw(&line, &route(1, Some(0), PatrolRouteType::Continue), seed, 3, 7),
      Some(2)
    );
    assert_eq!(
      draw(&line, &route(1, Some(2), PatrolRouteType::Stop), seed, 3, 7),
      Some(0)
    );
  }
}

#[test]
fn turns_back_at_a_dead_end_under_continue_and_ends_there_under_stop() {
  let line: GamePatrol = patrol(&patrols(), "line");

  assert_eq!(
    draw(&line, &route(2, Some(1), PatrolRouteType::Continue), 7, 3, 7),
    Some(1)
  );
  assert_eq!(draw(&line, &route(2, Some(1), PatrolRouteType::Stop), 7, 3, 7), None);

  // Walked: from the far end to the near end and back under continue; ended at the near end under stop.
  let mut world: World = World::new();
  let back: ObjectId = create(
    &mut world.objects,
    "dog",
    ClsId::SmDogS,
    Vec3::new(20.0, 0.0, 0.5),
    LEVEL,
  );
  let ends: ObjectId = create(
    &mut world.objects,
    "dog",
    ClsId::SmDogS,
    Vec3::new(20.0, 0.0, -0.5),
    LEVEL,
  );

  assert_eq!(
    world.follow(back, "line", PatrolRouteType::Continue),
    LoopOutcome::Taken
  );
  assert_eq!(world.follow(ends, "line", PatrolRouteType::Stop), LoopOutcome::Taken);
  step_until(&mut world, |world| !world.patrol_routes.get_routes().contains(ends));

  assert!(world.get_position(ends).length() <= MoveRequest::ACCEPTANCE_RADIUS);
  assert_eq!(world.navigation.get_request(ends), None);
  assert_eq!(
    world
      .patrol_routes
      .get_routes()
      .get(back)
      .map(|route| (route.point, route.previous)),
    Some((1, Some(0))),
    "turned back at the near end"
  );
}

#[test]
fn ends_the_walk_at_the_only_point_of_a_patrol_with_no_links() {
  let lone: GamePatrol = patrol(&patrols(), "lone");

  assert_eq!(draw(&lone, &route(0, None, PatrolRouteType::Continue), 7, 3, 7), None);

  let mut world: World = World::new();
  let dog: ObjectId = create(&mut world.objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);

  assert_eq!(world.follow(dog, "lone", PatrolRouteType::Continue), LoopOutcome::Taken);
  step_until(&mut world, |world| !world.patrol_routes.get_routes().contains(dog));

  assert!(world.get_position(dog).distance(Vec3::new(5.0, 0.0, 0.0)) <= MoveRequest::ACCEPTANCE_RADIUS);
  assert_eq!(world.navigation.get_request(dog), None);
}

#[test]
fn stops_a_follow_where_the_creature_stands_and_refuses_a_stop_of_none() {
  let mut world: World = World::new();
  let dog: ObjectId = create(&mut world.objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);

  assert_eq!(world.follow(dog, "line", PatrolRouteType::Continue), LoopOutcome::Taken);

  for _ in 0..50 {
    world.step();
  }

  let stood: Vec3 = world.get_position(dog);

  assert_eq!(
    world.apply(PatrolCommand::Stop { object: dog.get_raw() }),
    LoopOutcome::Taken
  );

  for _ in 0..50 {
    world.step();
  }

  assert_eq!(world.get_position(dog), stood);
  assert!(world.patrol_routes.get_routes().is_empty());
  assert!(world.navigation.get_requests().is_empty() && world.navigation.get_statuses().is_empty());
  assert!(world.locomotion.get_targets().is_empty());
  assert_eq!(
    world.apply(PatrolCommand::Stop { object: dog.get_raw() }),
    LoopOutcome::Refused(PatrolError::NotFollowing { object: dog.get_raw() })
  );
}

#[test]
fn drops_every_layers_rows_of_a_creature_taken_offline_or_released() {
  let mut world: World = World::new();
  let start: Vec3 = Vec3::new(1.0, 0.0, 0.0);
  let offline: ObjectId = create(&mut world.objects, "dog", ClsId::SmDogS, start, LEVEL);
  let released: ObjectId = create(&mut world.objects, "dog", ClsId::SmDogS, start, LEVEL);
  let kept: ObjectId = create(&mut world.objects, "dog", ClsId::SmDogS, start, LEVEL);

  for id in [offline, released, kept] {
    assert_eq!(world.follow(id, "loop", PatrolRouteType::Continue), LoopOutcome::Taken);
  }

  world.step();
  world.objects.take_offline(offline);
  world.objects.release(released);
  world.apply_deferred();

  assert_eq!(list(world.patrol_routes.get_routes()), [kept]);
  assert_eq!(list(world.navigation.get_requests()), [kept]);
  assert_eq!(list(world.navigation.get_statuses()), [kept]);
  assert_eq!(list(world.locomotion.get_targets()), [kept]);
  assert_eq!(world.navigation.get_status(kept), Some(MoveStatus::Moving));
}

/// Lists the objects with a row in `table`, in id order.
fn list<T>(table: &ObjectTable<T>) -> Vec<ObjectId> {
  table.iter().map(|(id, _)| id).collect()
}

#[test]
fn replaces_a_follow_with_a_new_one_starting_again_from_the_nearest_point() {
  let mut world: World = World::new();
  let dog: ObjectId = create(
    &mut world.objects,
    "dog",
    ClsId::SmDogS,
    Vec3::new(19.0, 0.0, 0.0),
    LEVEL,
  );

  assert_eq!(world.follow(dog, "loop", PatrolRouteType::Continue), LoopOutcome::Taken);
  assert_eq!(world.follow(dog, "line", PatrolRouteType::Stop), LoopOutcome::Taken);
  assert_eq!(
    world.patrol_routes.get_routes().get(dog),
    Some(&PatrolRoute {
      patrol: Arc::from("line"),
      point: 2,
      previous: None,
      route_type: PatrolRouteType::Stop,
    })
  );
}
