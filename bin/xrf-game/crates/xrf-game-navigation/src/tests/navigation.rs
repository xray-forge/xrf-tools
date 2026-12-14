use std::time::Duration;

use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::locomotion::move_target::MoveTarget;
use crate::navigation::move_request::MoveRequest;
use crate::navigation::move_status::MoveStatus;
use crate::navigation::navigation::Navigation;
use crate::navigation::navigation_context::NavigationContext;
use crate::state::navigation_stores::NavigationStores;
use crate::tests::fixtures::{LEVEL, create};

const GOAL: Vec3 = Vec3::new(5.0, 1.0, 0.0);

fn request() -> MoveRequest {
  MoveRequest {
    goal: GOAL,
    level_vertex: 9,
    speed: 1.5,
    acceptance_radius: MoveRequest::ACCEPTANCE_RADIUS,
  }
}

/// Steps navigation once over `objects`, setting the targets and statuses in `stores`.
fn step(stores: &mut NavigationStores, objects: &ObjectRegistry) {
  Navigation::step(
    &LoopTime::new(Duration::from_millis(10)),
    NavigationContext { stores, objects },
  );
}

/// Moves `id` in `objects` to `position`.
fn stand(objects: &mut ObjectRegistry, id: ObjectId, position: Vec3) {
  let place: ObjectPlace = objects.get_place(id).expect("a place");

  assert!(objects.move_to(id, ObjectPlace { position, ..place }));
}

/// Lists the objects with a row in `table`, in id order.
fn list<T>(table: &Store<T, Online>) -> Vec<ObjectId> {
  table.iter().map(|(id, _)| id).collect()
}

/// The layer boundary: navigation turns a hand-written request into a target and a status, with no goal source.
#[test]
fn targets_a_hand_written_requests_goal_and_says_it_reached_within_the_acceptance_radius() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut stores: NavigationStores = NavigationStores::default();

  stores.request_move(dog, request(), 0);

  assert_eq!(stores.statuses.get(dog).copied(), None, "not judged before a step");

  step(&mut stores, &objects);

  assert_eq!(stores.statuses.get(dog).copied(), Some(MoveStatus::Moving));
  assert_eq!(stores.requests.get(dog), Some(&request()));
  assert_eq!(
    stores.targets.get(dog),
    Some(&MoveTarget {
      position: GOAL,
      speed: 1.5,
      level_vertex: 9,
    })
  );

  stand(&mut objects, dog, GOAL + Vec3::new(0.0, 0.0, 0.11));
  step(&mut stores, &objects);

  assert_eq!(stores.statuses.get(dog).copied(), Some(MoveStatus::Moving), "11 cm off");

  stand(&mut objects, dog, GOAL + Vec3::new(0.0, 0.0, 0.09));
  step(&mut stores, &objects);

  assert_eq!(stores.statuses.get(dog).copied(), Some(MoveStatus::Reached), "9 cm off");

  // A new request is never read as reached before a step judged it.
  stores.request_move(dog, request(), 0);

  assert_eq!(stores.statuses.get(dog).copied(), None);
}

#[test]
fn says_a_goal_off_the_ground_reached_once_stood_under_it() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut stores: NavigationStores = NavigationStores::default();

  stores.request_move(dog, request(), 0);
  stand(&mut objects, dog, GOAL - Vec3::new(0.0, 0.6, 0.05));
  step(&mut stores, &objects);

  assert_eq!(stores.statuses.get(dog).copied(), Some(MoveStatus::Reached));
}

#[test]
fn drops_the_target_and_status_of_an_aborted_move_and_fails_one_for_an_unknown_object() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let unknown: ObjectId = ObjectId::of_index(40);
  let mut stores: NavigationStores = NavigationStores::default();

  stores.request_move(dog, request(), 0);
  stores.request_move(unknown, request(), 0);
  step(&mut stores, &objects);

  assert_eq!(stores.statuses.get(unknown).copied(), Some(MoveStatus::Failed));
  assert_eq!(stores.targets.get(unknown), None);

  stores.abort_move(dog);

  assert_eq!(
    (stores.requests.get(dog), stores.statuses.get(dog).copied()),
    (None, None)
  );

  step(&mut stores, &objects);

  assert_eq!(stores.targets.get(dog), None);
}

#[test]
fn fails_the_walk_of_a_creature_that_dies_and_leaves_it_where_it_fell() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut stores: NavigationStores = NavigationStores::default();

  stores.request_move(dog, request(), 0);
  step(&mut stores, &objects);
  objects.set_creature(dog, ObjectCreature { health: 0.0 });
  step(&mut stores, &objects);

  assert_eq!(stores.statuses.get(dog).copied(), Some(MoveStatus::Failed));
  assert_eq!(stores.targets.get(dog), None);
}

#[test]
fn drops_the_requests_and_statuses_of_objects_taken_offline_or_released() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let offline: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let released: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let kept: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut stores: NavigationStores = NavigationStores::default();

  for id in [offline, released, kept] {
    stores.request_move(id, request(), 0);
  }

  step(&mut stores, &objects);
  objects.take_lifecycle();
  objects.take_offline(offline);
  objects.release(released);

  let lifecycle: ObjectLifecycle = objects.take_lifecycle();

  stores.forget(&lifecycle);

  assert_eq!(list(&stores.requests), [kept]);
  assert_eq!(list(&stores.statuses), [kept]);
}

#[test]
fn keeps_only_the_targets_of_objects_with_a_request() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let requested: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let unrequested: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut stores: NavigationStores = NavigationStores::default();
  let stale: MoveTarget = MoveTarget {
    position: Vec3::X,
    speed: 1.0,
    level_vertex: 0,
  };

  stores.targets.insert(requested, stale, 0);
  stores.targets.insert(unrequested, stale, 0);
  stores.statuses.insert(unrequested, MoveStatus::Moving, 0);
  stores.request_move(requested, request(), 0);
  step(&mut stores, &objects);

  assert_eq!(list(&stores.targets), [requested]);
  assert_eq!(list(&stores.statuses), [requested]);
  assert_eq!(stores.targets.get(requested).map(|target| target.position), Some(GOAL));
}
