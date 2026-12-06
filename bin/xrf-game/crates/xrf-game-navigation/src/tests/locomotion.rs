use std::f32::consts::{FRAC_PI_2, PI};
use std::time::Duration;

use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry};
use xrf_math::glam::{Vec3, Vec3Swizzles};
use xrf_spawn::ClsId;

use crate::locomotion::locomotion::Locomotion;
use crate::locomotion::locomotion_context::LocomotionContext;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::locomotion::move_target::MoveTarget;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::tests::fixtures::{LEVEL, create, locomotion, navigation_grid};

/// Place at `position` facing heading `yaw`, on the test level.
fn place(position: Vec3, yaw: f32) -> ObjectPlace {
  ObjectPlace {
    position,
    direction: Vec3::new(0.0, yaw, 0.0),
    level: Some(LEVEL),
    game_vertex: Some(0),
    level_vertex: Some(0),
  }
}

fn target(position: Vec3, speed: f32) -> MoveTarget {
  MoveTarget {
    position,
    speed,
    level_vertex: 9,
  }
}

fn settings(rotation_rate: f32) -> LocomotionSettings {
  LocomotionSettings {
    max_walk_speed: 1.0,
    max_run_speed: 3.0,
    rotation_rate,
  }
}

/// Asserts `actual` is within a hundredth of a millimetre of `expected` on every axis.
fn assert_near(actual: Vec3, expected: Vec3) {
  assert!(actual.abs_diff_eq(expected, 1e-5), "{actual} is not {expected}");
}

#[test]
fn moves_its_speed_toward_the_target_in_the_plane_with_the_height_following_by_the_same_share() {
  // 5 m away in the plane and 1 m up; a metre a second for a second covers a fifth of the way.
  let moved: ObjectPlace = Locomotion::advance(
    place(Vec3::ZERO, 0.0),
    &target(Vec3::new(3.0, 1.0, 4.0), 1.0),
    &settings(100.0),
    1.0,
  );

  assert_near(moved.position, Vec3::new(0.6, 0.2, 0.8));
  assert_eq!(moved.level_vertex, Some(9));
  assert_eq!(moved.level, Some(LEVEL));
  assert_eq!(moved.game_vertex, Some(0));
}

#[test]
fn stops_at_the_target_never_past_it() {
  let goal: Vec3 = Vec3::new(0.3, 0.5, 0.4);
  let moved: ObjectPlace = Locomotion::advance(place(Vec3::ZERO, 0.0), &target(goal, 2.0), &settings(100.0), 1.0);

  assert_eq!(moved.position, goal, "exactly there, not a rounding off");
}

#[test]
fn turns_toward_its_travel_at_its_rotation_rate_and_faces_it_once_turned() {
  // Facing +z, travelling +x: a quarter turn right, which the facing reads as minus a quarter turn.
  let start: ObjectPlace = place(Vec3::ZERO, 0.0);
  let goal: MoveTarget = target(Vec3::new(10.0, 0.0, 0.0), 1.0);
  let turned: ObjectPlace = Locomotion::advance(start, &goal, &settings(2.5), 0.1);

  assert!((turned.direction.y - -0.25).abs() < 1e-6, "{}", turned.direction.y);

  let faced: ObjectPlace = Locomotion::advance(start, &goal, &settings(100.0), 0.1);

  assert_eq!(faced.direction.y, ObjectPlace::get_facing(Vec3::X).y);
  assert!((faced.direction.y - -FRAC_PI_2).abs() < 1e-6);
}

#[test]
fn turns_the_short_way_across_a_half_turn() {
  // From 3 radians to -3, the short way is 0.28 radians on through the half turn, not 6 back.
  let travel: Vec3 = Vec3::new(-(-3.0_f32).sin(), 0.0, (-3.0_f32).cos());
  let turned: ObjectPlace =
    Locomotion::advance(place(Vec3::ZERO, 3.0), &target(travel * 10.0, 1.0), &settings(1.0), 0.1);

  assert!((turned.direction.y - 3.1).abs() < 1e-5, "{}", turned.direction.y);

  let faced: ObjectPlace = Locomotion::advance(place(Vec3::ZERO, 3.0), &target(travel * 10.0, 1.0), &settings(PI), 1.0);

  assert!((faced.direction.y - -3.0).abs() < 1e-5, "{}", faced.direction.y);
}

/// The layer boundary: locomotion moves an object by a hand-written target, with no patrol or navigation.
#[test]
fn moves_an_object_by_a_hand_written_target_writing_its_place_as_a_move() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut locomotion: Locomotion = locomotion();
  let time: LoopTime = LoopTime::new(Duration::from_millis(10));

  locomotion.set_target(dog, target(Vec3::new(10.0, 0.0, 0.0), 2.0));

  for _ in 0..100 {
    locomotion
      .step(
        &time,
        LocomotionContext {
          objects: &mut objects,
          navigation_grid: None,
        },
      )
      .expect("locomotion steps");
  }

  let moved: ObjectPlace = objects.get_place(dog).expect("a place");

  // Two metres a second for a second, turned by the dog's 2.5 radians a second from facing +z to facing +x.
  assert_near(moved.position, Vec3::new(2.0, 0.0, 0.0));
  assert!((moved.direction.y - -FRAC_PI_2).abs() < 1e-6, "{}", moved.direction.y);
  assert_eq!(moved.level_vertex, Some(9));
  assert_eq!(objects.get_teleports(dog), 0, "moved, never teleported");
}

/// Walks a dog from `start` toward `goal` at a metre a second over the test navigation grid, returning its place after
/// each of `ticks` ticks of ten milliseconds.
fn walk_on_grid(start: Vec3, goal: Vec3, ticks: usize) -> Vec<ObjectPlace> {
  let grid: NavigationGrid = navigation_grid();
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, start, LEVEL);
  let mut locomotion: Locomotion = locomotion();
  let time: LoopTime = LoopTime::new(Duration::from_millis(10));

  locomotion.set_target(dog, target(goal, 1.0));

  (0..ticks)
    .map(|_| {
      locomotion
        .step(
          &time,
          LocomotionContext {
            objects: &mut objects,
            navigation_grid: Some(&grid),
          },
        )
        .expect("locomotion steps");
      objects.get_place(dog).expect("a place")
    })
    .collect()
}

#[test]
fn follows_the_plane_of_a_slope_writing_the_node_it_stands_on() {
  // The target floats 3 m up, so a height following it would climb a metre and a half by the slope's centre.
  let walked: Vec<ObjectPlace> = walk_on_grid(Vec3::ZERO, Vec3::new(2.0, 3.0, 0.0), 250);
  // By the cell a point rounds into, as the grid finds it.
  let ground = |x: f32| match (x + 0.5).floor() as i32 {
    0 => 0.0,
    1 => 0.5 + 0.5 * (x - 1.0),
    _ => 1.0,
  };

  for place in &walked {
    assert!(
      (place.position.y - ground(place.position.x)).abs() < 1e-4,
      "{} off the ground",
      place.position
    );
  }

  assert!((walked[99].position.x - 1.0).abs() < 1e-4);
  assert_eq!(walked[99].level_vertex, Some(3), "the slope's node, not the target's");
  assert_eq!(walked[249].position.xz(), Vec3::new(2.0, 3.0, 0.0).xz());
  assert_eq!(walked[249].level_vertex, Some(4));
}

#[test]
fn falls_back_to_the_targets_height_off_the_grid() {
  // From the flat node at 1 m into the empty cell from x 2.5 on, toward a target 3 m up at its centre.
  let goal: Vec3 = Vec3::new(3.0, 3.0, 0.0);
  let walked: Vec<ObjectPlace> = walk_on_grid(Vec3::new(2.0, 1.0, 0.0), goal, 120);

  assert!((walked[39].position.y - 1.0).abs() < 1e-4, "{}", walked[39].position);
  assert_eq!(walked[39].level_vertex, Some(4));

  let off: ObjectPlace = walked[69];

  assert!(off.position.y > 1.0 && off.position.y < 3.0, "{}", off.position);
  assert_eq!(off.level_vertex, Some(9), "the target's vertex off the grid");
  assert_eq!(walked[119].position, goal);
}

#[test]
fn walks_the_same_bits_twice() {
  let bits = || -> Vec<[u32; 4]> {
    walk_on_grid(Vec3::new(0.0, 0.0, 0.3), Vec3::new(3.0, 3.0, -0.2), 400)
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

#[test]
fn leaves_an_object_at_its_target_and_one_of_a_section_with_no_settings_where_they_stand() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let arrived: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::new(1.0, 0.0, 1.0), LEVEL);
  let unread: ObjectId = create(&mut objects, "snork", ClsId::SmSnork, Vec3::ZERO, LEVEL);
  let mut locomotion: Locomotion = locomotion();
  let before: ObjectRegistry = objects.clone();

  locomotion.set_target(
    arrived,
    MoveTarget {
      level_vertex: 0,
      ..target(Vec3::new(1.0, 0.0, 1.0), 2.0)
    },
  );
  locomotion.set_target(unread, target(Vec3::new(10.0, 0.0, 0.0), 2.0));
  locomotion
    .step(
      &LoopTime::new(Duration::from_millis(10)),
      LocomotionContext {
        objects: &mut objects,
        navigation_grid: None,
      },
    )
    .expect("locomotion steps");

  assert_eq!(objects.get_place(arrived), before.get_place(arrived));
  assert_eq!(objects.get_place(unread), before.get_place(unread));
}

#[test]
fn drops_the_target_of_an_object_taken_offline_or_released() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let offline: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let released: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let kept: ObjectId = create(&mut objects, "dog", ClsId::SmDogS, Vec3::ZERO, LEVEL);
  let mut locomotion: Locomotion = locomotion();

  for id in [offline, released, kept] {
    locomotion.set_target(id, target(Vec3::X, 1.0));
  }

  objects.take_lifecycle();
  objects.take_offline(offline);
  objects.release(released);

  let lifecycle: ObjectLifecycle = objects.take_lifecycle();

  locomotion.apply_deferred(&lifecycle);

  assert_eq!(
    locomotion
      .get_targets()
      .iter()
      .map(|(id, _)| id)
      .collect::<Vec<ObjectId>>(),
    [kept]
  );
}

#[test]
fn sets_clears_and_keeps_targets_as_navigation_asks() {
  let mut locomotion: Locomotion = locomotion();
  let first: ObjectId = ObjectId::of_index(1);
  let second: ObjectId = ObjectId::of_index(2);

  locomotion.set_target(first, target(Vec3::X, 1.0));
  locomotion.set_target(second, target(Vec3::Z, 1.0));
  locomotion.set_target(first, target(Vec3::Y, 2.0));

  assert_eq!(locomotion.get_target(first), Some(&target(Vec3::Y, 2.0)));

  locomotion.clear_target(first);
  locomotion.retain_targets(|id| id != second);

  assert!(locomotion.get_targets().is_empty());
}
