//! Falls bodies knocked down or dead until they lie, and gets up the living.

use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace};
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{ObstacleMotion, ObstaclePart, ObstaclePlace, ObstacleShape};

use crate::event::movement_event::MovementEvent;
use crate::knockdown::blow::Blow;
use crate::knockdown::knockdowns::Knockdowns;
use crate::knockdown::state::knockdown::Knockdown;
use crate::knockdown::state::knockdown_stage::KnockdownStage;
use crate::mode::movement_mode::MovementMode;
use crate::mode::walk_stance::WalkStance;
use crate::movement::Movement;
use crate::tests::fixture_bodies::{FallScene, TestBodies};
use crate::tests::fixture_levels::floor;
use crate::tests::fixtures::objects;

/// Ticks a fall may take before a test gives up: seven seconds.
const MOST_TICKS: u64 = 700;

fn scene() -> FallScene {
  FallScene::new(floor(), objects())
}

/// A blow on the upper part along `+x`.
fn blow() -> Blow {
  Blow {
    change: Vec3::new(3.0, 1.0, 0.0),
    struck: Some(0),
  }
}

fn knock_down(scene: &mut FallScene, id: ObjectId) -> bool {
  Knockdowns::begin(&mut scene.lend(), id, blow()).expect("begun")
}

fn is_lying(scene: &FallScene, id: ObjectId) -> bool {
  scene
    .knockdowns
    .get(id)
    .is_some_and(|down| matches!(down.stage, KnockdownStage::Lying { .. }))
}

#[test]
fn falls_the_way_it_was_struck_lies_and_gets_up_to_walk_on() {
  let mut scene: FallScene = scene();
  let id: ObjectId = scene.add(Vec3::ZERO, 1.0);

  assert!(knock_down(&mut scene, id));
  assert_eq!(scene.get_mode(id), MovementMode::Down);

  scene.step_until(MOST_TICKS, |scene| is_lying(scene, id));

  let place: ObjectPlace = scene.objects.get_place(id).expect("a place");

  assert!(
    place.position.x > 0.3,
    "it went the way it was struck: {}",
    place.position
  );
  assert!(
    place.position.y.abs() < 0.2,
    "its record lies with it: {}",
    place.position
  );

  scene.step_until(MOST_TICKS, |scene| {
    scene.knockdowns.get(id).is_some_and(Knockdown::is_rising)
  });

  let ticks: u64 = scene.step_until(MOST_TICKS, |scene| !scene.knockdowns.contains(id));

  assert!((49..=51).contains(&ticks), "it gets up as long as its motion: {ticks}");
  assert_eq!(scene.get_mode(id), MovementMode::NavWalk);
  assert!(scene.movers.get(id).expect("a mover").steady_until > scene.tick);

  let place: ObjectPlace = scene.objects.get_place(id).expect("a place");

  assert!(place.position.y.abs() < 1e-3, "on the ground: {}", place.position);
  assert!(place.direction != Vec3::ZERO, "it faces as it got up");
}

#[test]
fn tells_a_landing_once_its_body_meets_the_ground_from_the_air() {
  let mut scene: FallScene = scene();
  let id: ObjectId = scene.add(Vec3::Y * 2.0, 1.0);

  assert!(knock_down(&mut scene, id));
  scene.step_until(MOST_TICKS, |scene| is_lying(scene, id));

  assert!(
    scene
      .events
      .iter()
      .any(|told| told.mover == id && matches!(told.event, MovementEvent::Landing(landing) if landing.speed > 4.0)),
    "{:?}",
    scene.events
  );
}

#[test]
fn leaves_the_dead_lying_offline_too_and_stands_the_living() {
  let mut scene: FallScene = scene();
  let dead: ObjectId = scene.add(Vec3::ZERO, 0.0);
  let living: ObjectId = scene.add(Vec3::X * 8.0, 1.0);

  assert!(knock_down(&mut scene, dead) && knock_down(&mut scene, living));
  scene.step(300);
  assert!(is_lying(&scene, dead));
  scene.objects.take_lifecycle();

  let lain: Knockdown = scene.knockdowns.get(dead).expect("it lies").clone();

  // Down again, so it is as it goes offline.
  scene.movers.get_mut(living, scene.tick).expect("a mover").steady_until = 0;
  assert!(knock_down(&mut scene, living));
  scene.objects.take_offline(dead);
  scene.objects.take_offline(living);

  let lifecycle: ObjectLifecycle = scene.objects.take_lifecycle();

  Movement::forget(
    &mut scene.physics,
    &mut scene.objects,
    &mut scene.movers,
    &mut scene.bodies,
    &mut scene.knockdowns,
    &lifecycle,
  )
  .expect("forgotten");

  assert_eq!(scene.knockdowns.get(dead), Some(&lain));
  assert!(!scene.knockdowns.contains(living));
}

#[test]
fn falls_no_more_parts_at_once_than_its_budget() {
  let mut scene: FallScene = scene();
  let most: usize = Knockdowns::PART_BUDGET / 2;
  let ids: Vec<ObjectId> = (0..=most)
    .map(|index| scene.add(Vec3::new(index as f32 % 16.0, 0.0, (index / 16) as f32), 0.0))
    .collect();
  let begun: usize = ids.iter().filter(|id| knock_down(&mut scene, **id)).count();

  assert_eq!(begun, most);
  assert_eq!(
    scene.get_mode(ids[most]),
    MovementMode::NavWalk,
    "the last waits as it was"
  );
}

#[test]
fn knocks_down_no_flyer_and_none_without_a_ragdoll() {
  let mut scene: FallScene = scene();
  let id: ObjectId = scene.add(Vec3::ZERO, 1.0);

  scene.movers.get_mut(id, 1).expect("a mover").mode = MovementMode::Fly;
  assert!(!knock_down(&mut scene, id));

  scene.movers.get_mut(id, 1).expect("a mover").mode = MovementMode::NavWalk;
  scene.ragdolls.ragdoll = None;
  assert!(!knock_down(&mut scene, id));
  assert!(scene.knockdowns.is_empty());
}

#[test]
fn falls_on_from_a_copy_of_its_rows_exactly_as_it_went() {
  let mut scene: FallScene = scene();
  let id: ObjectId = scene.add(Vec3::ZERO, 1.0);

  assert!(knock_down(&mut scene, id));
  scene.step(20);

  let mut other: FallScene = FallScene {
    movers: scene.movers.clone(),
    bodies: scene.bodies.clone(),
    knockdowns: scene.knockdowns.clone(),
    objects: scene.objects.clone(),
    tick: scene.tick,
    ..FallScene::new(floor(), objects())
  };

  scene.step(100);
  other.step(100);

  assert_eq!(scene.knockdowns.get(id), other.knockdowns.get(id));
}

#[test]
fn stands_one_whose_row_holds_the_parts_of_another_body() {
  let mut scene: FallScene = scene();
  let id: ObjectId = scene.add(Vec3::ZERO, 1.0);
  let other: ObjectId = scene.add(Vec3::X * 8.0, 1.0);

  assert!(knock_down(&mut scene, id) && knock_down(&mut scene, other));
  scene.knockdowns.get_mut(id, scene.tick).expect("a row").parts.pop();
  scene.step(1);

  assert!(!scene.knockdowns.contains(id));
  assert_eq!(scene.get_mode(id), MovementMode::NavWalk);
  assert_eq!(scene.get_mode(other), MovementMode::Down, "a body that fits falls on");
}

#[test]
fn gets_the_player_up_crouched_where_the_ceiling_is_low_with_its_eye_back_over_its_feet() {
  let mut scene: FallScene = scene();
  let player: ObjectId = scene.walk_player();
  assert!(knock_down(&mut scene, player));
  scene.step_until(MOST_TICKS, |scene| is_lying(scene, player));

  let lain: f32 = scene.bodies.get(player).expect("a body").camera.position.y;

  assert!(lain < 0.8, "its eye fell with it: {lain}");

  put_slab(&mut scene, Vec3::Y * 1.7, Vec3::new(10.0, 0.1, 10.0));
  scene.step_until(MOST_TICKS, |scene| !scene.knockdowns.contains(player));

  let body = scene.bodies.get(player).expect("a body");
  let feet: Vec3 = scene.objects.get_place(player).expect("a place").position;

  assert_eq!(scene.get_mode(player), MovementMode::Walk);
  assert_ne!(body.walk.stance, WalkStance::Standing);
  assert!(body.walk.character.is_held());
  assert!((body.get_feet() - feet).length() < 1e-3);
}

/// Puts a slab of `half_extents` about `position` into the scene's level.
fn put_slab(scene: &mut FallScene, position: Vec3, half_extents: Vec3) {
  let slab: ObstacleShape = ObstacleShape::new(&[ObstaclePart::Box {
    center: Vec3::ZERO,
    rotation: Quat::IDENTITY,
    half_extents,
  }])
  .expect("a slab");

  scene
    .physics
    .create_obstacle(
      &slab,
      ObstacleMotion::Static,
      ObstaclePlace {
        position,
        rotation: Quat::IDENTITY,
      },
    )
    .expect("a slab");
}

#[test]
fn gets_the_player_up_a_step_aside_from_a_wall_it_lies_against() {
  let mut scene: FallScene = scene();
  let player: ObjectId = scene.walk_player();

  assert!(knock_down(&mut scene, player));
  scene.step_until(MOST_TICKS, |scene| is_lying(scene, player));

  let lain: Vec3 = scene.objects.get_place(player).expect("a place").position;

  put_slab(&mut scene, lain + Vec3::new(0.0, 1.5, 0.2), Vec3::new(3.0, 1.0, 0.1));
  scene.step_until(MOST_TICKS, |scene| !scene.knockdowns.contains(player));

  let feet: Vec3 = scene.objects.get_place(player).expect("a place").position;

  assert_eq!(
    scene.bodies.get(player).expect("a body").walk.stance,
    WalkStance::Standing
  );
  assert!(
    (0.2..1.6).contains(&(feet - lain).with_y(0.0).length()),
    "{lain} to {feet}"
  );
}

#[test]
fn stands_the_player_back_where_it_was_knocked_down_when_there_is_no_room_near_it() {
  let mut scene: FallScene = scene();
  let player: ObjectId = scene.walk_player();
  let left: Vec3 = scene.objects.get_place(player).expect("a place").position;

  Knockdowns::begin(
    &mut scene.lend(),
    player,
    Blow {
      change: Vec3::new(6.0, 3.0, 0.0),
      struck: None,
    },
  )
  .expect("knocked down");
  scene.step_until(MOST_TICKS, |scene| is_lying(scene, player));

  let lain: Vec3 = scene.objects.get_place(player).expect("a place").position;

  assert!(lain.x - left.x > 2.6, "thrown clear of where it stood: {lain}");
  put_slab(&mut scene, lain.with_y(left.y + 0.7), Vec3::new(1.7, 0.1, 3.0));
  scene.step(150);
  assert!(is_lying(&scene, player), "it waits for room first");
  scene.step_until(MOST_TICKS, |scene| !scene.knockdowns.contains(player));
  assert_eq!(scene.objects.get_place(player).expect("a place").position, left);
}

#[test]
fn keeps_the_player_down_while_there_is_no_room_anywhere() {
  let mut scene: FallScene = scene();
  let player: ObjectId = scene.walk_player();

  assert!(knock_down(&mut scene, player));
  scene.step_until(MOST_TICKS, |scene| is_lying(scene, player));
  put_slab(&mut scene, Vec3::Y * 0.7, Vec3::new(10.0, 0.1, 10.0));
  scene.step(500);
  assert!(is_lying(&scene, player));
}

#[test]
fn drops_again_what_lies_on_one_getting_up() {
  let mut scene: FallScene = scene();
  let under: ObjectId = scene.add(Vec3::ZERO, 1.0);

  assert!(knock_down(&mut scene, under));
  scene.step_until(MOST_TICKS, |scene| is_lying(scene, under));

  let feet: Vec3 = scene.objects.get_place(under).expect("a place").position;
  let over: ObjectId = scene.add(feet + Vec3::Y * 0.3, 0.0);

  assert!(Knockdowns::begin(&mut scene.lend(), over, Blow::default()).expect("begun"));

  scene.knockdowns.get_mut(over, 1).expect("a row").stage = KnockdownStage::Lying { since: 0 };
  scene.step_until(MOST_TICKS, |scene| {
    scene.knockdowns.get(under).is_some_and(Knockdown::is_rising)
  });

  assert!(scene.knockdowns.get(over).is_some_and(Knockdown::is_falling));
  assert_eq!(TestBodies::UP_TIME, 0.5);
}
