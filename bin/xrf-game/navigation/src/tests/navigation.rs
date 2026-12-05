use std::time::Duration;

use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry, ObjectTable};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::locomotion::locomotion::Locomotion;
use crate::locomotion::move_target::MoveTarget;
use crate::navigation::move_request::MoveRequest;
use crate::navigation::move_status::MoveStatus;
use crate::navigation::navigation::Navigation;
use crate::navigation::navigation_context::NavigationContext;
use crate::tests::fixtures::{LEVEL, create, locomotion};

const GOAL: Vec3 = Vec3::new(5.0, 1.0, 0.0);

fn request() -> MoveRequest {
  MoveRequest {
    goal: GOAL,
    level_vertex: 9,
    speed: 1.5,
    acceptance_radius: MoveRequest::ACCEPTANCE_RADIUS,
  }
}

/// Steps `navigation` once over `objects`, setting `locomotion`'s targets.
fn step(navigation: &mut Navigation, objects: &ObjectRegistry, locomotion: &mut Locomotion) {
  navigation
    .step(
      &LoopTime::new(Duration::from_millis(10)),
      NavigationContext { objects, locomotion },
    )
    .expect("navigation steps");
}

/// Moves `id` in `objects` to `position`.
fn stand(objects: &mut ObjectRegistry, id: ObjectId, position: Vec3) {
  let place: ObjectPlace = objects.get_place(id).expect("a place");

  assert!(objects.move_to(id, ObjectPlace { position, ..place }));
}

/// Lists the objects with a row in `table`, in id order.
fn list<T>(table: &ObjectTable<T>) -> Vec<ObjectId> {
  table.iter().map(|(id, _)| id).collect()
}

/// The layer boundary: navigation turns a hand-written request into a target and a status, with no goal source.
#[test]
fn targets_a_hand_written_requests_goal_and_says_it_reached_within_the_acceptance_radius() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut navigation: Navigation = Navigation::default();
  let mut locomotion: Locomotion = locomotion();

  navigation.request_move(dog, request());

  assert_eq!(navigation.get_status(dog), None, "not judged before a step");

  step(&mut navigation, &objects, &mut locomotion);

  assert_eq!(navigation.get_status(dog), Some(MoveStatus::Moving));
  assert_eq!(navigation.get_request(dog), Some(&request()));
  assert_eq!(
    locomotion.get_target(dog),
    Some(&MoveTarget {
      position: GOAL,
      speed: 1.5,
      level_vertex: 9,
    })
  );

  stand(&mut objects, dog, GOAL + Vec3::new(0.0, 0.0, 0.11));
  step(&mut navigation, &objects, &mut locomotion);

  assert_eq!(navigation.get_status(dog), Some(MoveStatus::Moving), "11 cm off");

  stand(&mut objects, dog, GOAL + Vec3::new(0.0, 0.0, 0.09));
  step(&mut navigation, &objects, &mut locomotion);

  assert_eq!(navigation.get_status(dog), Some(MoveStatus::Reached), "9 cm off");

  // A new request is never read as reached before a step judged it.
  navigation.request_move(dog, request());

  assert_eq!(navigation.get_status(dog), None);
}

#[test]
fn says_a_goal_off_the_ground_reached_once_stood_under_it() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut navigation: Navigation = Navigation::default();
  let mut locomotion: Locomotion = locomotion();

  navigation.request_move(dog, request());
  stand(&mut objects, dog, GOAL - Vec3::new(0.0, 0.6, 0.05));
  step(&mut navigation, &objects, &mut locomotion);

  assert_eq!(navigation.get_status(dog), Some(MoveStatus::Reached));
}

#[test]
fn drops_the_target_and_status_of_an_aborted_move_and_fails_one_for_an_unknown_object() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let unknown: ObjectId = ObjectId::of_index(40);
  let mut navigation: Navigation = Navigation::default();
  let mut locomotion: Locomotion = locomotion();

  navigation.request_move(dog, request());
  navigation.request_move(unknown, request());
  step(&mut navigation, &objects, &mut locomotion);

  assert_eq!(navigation.get_status(unknown), Some(MoveStatus::Failed));
  assert_eq!(locomotion.get_target(unknown), None);

  navigation.abort_move(dog);

  assert_eq!((navigation.get_request(dog), navigation.get_status(dog)), (None, None));

  step(&mut navigation, &objects, &mut locomotion);

  assert_eq!(locomotion.get_target(dog), None);
}

#[test]
fn fails_the_walk_of_a_creature_that_dies_and_leaves_it_where_it_fell() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut navigation: Navigation = Navigation::default();
  let mut locomotion: Locomotion = locomotion();

  navigation.request_move(dog, request());
  step(&mut navigation, &objects, &mut locomotion);
  objects.set_creature(dog, ObjectCreature { health: 0.0 });
  step(&mut navigation, &objects, &mut locomotion);

  assert_eq!(navigation.get_status(dog), Some(MoveStatus::Failed));
  assert_eq!(locomotion.get_target(dog), None);
}

#[test]
fn drops_the_requests_and_statuses_of_objects_taken_offline_or_released() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let offline: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let released: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let kept: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut navigation: Navigation = Navigation::default();
  let mut locomotion: Locomotion = locomotion();

  for id in [offline, released, kept] {
    navigation.request_move(id, request());
  }

  step(&mut navigation, &objects, &mut locomotion);
  objects.take_lifecycle();
  objects.take_offline(offline);
  objects.release(released);

  let lifecycle: ObjectLifecycle = objects.take_lifecycle();

  navigation.apply_deferred(&lifecycle);

  assert_eq!(list(navigation.get_requests()), [kept]);
  assert_eq!(list(navigation.get_statuses()), [kept]);
}
