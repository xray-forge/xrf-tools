use std::f32::consts::FRAC_PI_2;

use xrf_game_contract::MovementHeading;
use xrf_game_objects::{ObjectId, ObjectPlace, TeleportCause};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::goal::move_goal::MoveGoal;
use crate::goal::move_request::MoveRequest;
use crate::goal::move_source::MoveSource;
use crate::goal::move_status::MoveStatus;
use crate::path::path_follower::PathFollower;
use crate::planning::path_request::PathRequest;
use crate::steering::steering_output::SteeringOutput;
use crate::tests::fixtures::{LEVEL, World, create, ground_vertex};

/// Radians a test dog turns in a tick of ten milliseconds, at the 2.5 a second of its section.
const TURN: f32 = 0.025;

/// Creates a dog at the origin of `world` facing the record heading `y`.
fn create_dog(world: &mut World, y: f32) -> ObjectId {
  let dog: ObjectId = create(&mut world.objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let place: ObjectPlace = world.objects.get_place(dog).expect("a place");

  world.objects.teleport_to(
    dog,
    ObjectPlace {
      direction: Vec3::new(0.0, y, 0.0),
      ..place
    },
    TeleportCause::Pose,
  );

  dog
}

/// Asks to walk to `position` on the test ground at two metres a second.
fn go(position: Vec3) -> MoveRequest {
  MoveRequest::Go {
    source: MoveSource::Patrol,
    goal: MoveGoal {
      position,
      level_vertex: Some(ground_vertex(position)),
      speed: 2.0,
      acceptance_radius: MoveGoal::ACCEPTANCE_RADIUS,
      is_stop: true,
    },
  }
}

/// Steers `id` as `request` and `focus` ask, its path planned first.
fn steer(world: &mut World, id: ObjectId, request: Option<MoveRequest>, focus: Option<Vec3>) -> SteeringOutput {
  if let Some(MoveRequest::Go { source, goal }) = request {
    world.plan(&[PathRequest { id, source, goal }]);
  }

  world.steer(id, request, focus).expect("a creature")
}

#[test]
fn turns_to_its_way_at_its_rotation_rate_and_faces_it_exactly_once_turned() {
  let mut world: World = World::new();
  let dog: ObjectId = create_dog(&mut world, 0.0);
  let goal: Vec3 = Vec3::new(10.0, 0.0, 0.0);
  let first: SteeringOutput = steer(&mut world, dog, Some(go(goal)), None);

  // Facing +z and going +x from the first tick, whatever is left to turn.
  assert!(first.velocity.abs_diff_eq(Vec3::new(0.025, 0.0, 0.0), 1e-6));
  assert!((first.heading.yaw - TURN).abs() < 1e-6, "{}", first.heading.yaw);

  for _ in 0..100 {
    let output: SteeringOutput = steer(&mut world, dog, Some(go(goal)), None);

    world.walk(dog, output);
  }

  let place: ObjectPlace = world.objects.get_place(dog).expect("a place");

  assert_eq!(place.direction.y, ObjectPlace::get_facing(Vec3::X).y);
  assert!((place.direction.y - -FRAC_PI_2).abs() < 1e-6);
  // Gaining 2.5 m/s a second to 2 m/s, in 0.8 s, and on at that.
  assert!(
    place.position.abs_diff_eq(Vec3::new(1.21, 0.0, 0.0), 1e-2),
    "{}",
    place.position
  );
}

#[test]
fn turns_the_short_way_across_a_half_turn() {
  let mut world: World = World::new();
  // From 3.13 radians to -3.13, the short way is a hundredth of a turn on through the half turn, not 6 radians back.
  let dog: ObjectId = create_dog(&mut world, 3.13);
  let way: Vec3 = Vec3::new(-(-3.13_f32).sin(), 0.0, (-3.13_f32).cos());
  let output: SteeringOutput = steer(&mut world, dog, None, Some(way * 10.0));

  assert!((output.heading.yaw - 3.13).abs() < 1e-5, "{}", output.heading.yaw);
}

/// Facing is apart from travel: a creature walks one way and looks another.
#[test]
fn faces_its_focus_whatever_way_it_walks() {
  let mut world: World = World::new();
  let dog: ObjectId = create_dog(&mut world, 0.0);

  for _ in 0..100 {
    let output: SteeringOutput = steer(
      &mut world,
      dog,
      Some(go(Vec3::new(10.0, 0.0, 0.0))),
      Some(Vec3::new(2.0, 0.0, -1_000.0)),
    );

    world.walk(dog, output);
  }

  let place: ObjectPlace = world.objects.get_place(dog).expect("a place");

  assert!(place.position.x > 1.1, "walked");
  assert!(place.direction.y.abs() > 2.4, "turned round, not along its way");
}

/// Holding stands a creature still and keeps the path of the source it holds back, so that walks on after.
#[test]
fn stands_with_its_path_kept_while_held_and_loses_it_when_asked_nothing() {
  let mut world: World = World::new();
  let dog: ObjectId = create_dog(&mut world, 0.0);

  steer(&mut world, dog, Some(go(Vec3::X)), None);

  // Held, it is not blocked, so how long it has not got on is counted anew.
  let path: Option<PathFollower> = world
    .stores
    .paths
    .get(dog)
    .cloned()
    .map(|path| PathFollower { progress: None, ..path });
  let held: SteeringOutput = steer(&mut world, dog, Some(MoveRequest::Hold), None);

  assert_eq!(held.velocity, Vec3::ZERO);
  assert_eq!(
    held.heading,
    MovementHeading::of_angles(Vec3::ZERO),
    "turned no further"
  );
  assert!(path.as_ref().is_some_and(|path| path.status == MoveStatus::Moving));
  assert_eq!(world.stores.paths.get(dog).cloned(), path);

  steer(&mut world, dog, None, None);

  assert!(world.stores.paths.is_empty());
}

#[test]
fn begins_a_new_path_for_another_goal() {
  let mut world: World = World::new();
  let dog: ObjectId = create_dog(&mut world, 0.0);
  let beyond: MoveRequest = go(Vec3::new(0.0, 0.0, 1_000.0));

  steer(&mut world, dog, Some(beyond), None);

  let status = |world: &World| world.stores.paths.get(dog).map(|path| path.status);

  assert_eq!(status(&world), Some(MoveStatus::Failed), "no ground near");
  steer(&mut world, dog, Some(go(Vec3::X * 5.0)), None);
  assert_eq!(status(&world), Some(MoveStatus::Moving));
}

#[test]
fn writes_a_path_only_when_it_changes_and_steers_nothing_without_a_record() {
  let mut world: World = World::new();
  let dog: ObjectId = create_dog(&mut world, 0.0);

  steer(&mut world, dog, Some(go(Vec3::X)), None);
  world.time.tick = 5;
  steer(&mut world, dog, Some(go(Vec3::X)), None);

  assert_eq!(world.stores.paths.get_changed_tick(dog), Some(0));
  assert_eq!(world.steer(ObjectId::of_index(40), Some(go(Vec3::X)), None), None);
}
