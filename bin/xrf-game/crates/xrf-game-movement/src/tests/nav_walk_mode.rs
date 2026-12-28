use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use xrf_game_contract::{MoveInput, MovementCapabilities, MovementHeading, MovementInputState, StaminaExertion};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectPlace, ObjectRegistry};
use xrf_math::glam::{Vec2, Vec3};
use xrf_navigation_mesh::NavigationMesh;
use xrf_navigation_mesh::fixtures::FloorPlan;
use xrf_physics::PhysicsWorld;

use crate::mode::movement_mode::MovementMode;
use crate::movement::Movement;
use crate::movement_config::MovementConfig;
use crate::movement_context::MovementContext;
use crate::mover::Mover;
use crate::tests::fixtures::{objects, player_id};

/// Creates floor half a metre up, 20 m by 20 m, that ends at `x`.
fn create_floor(x: f32) -> NavigationMesh {
  let (_, mesh) = FloorPlan::new(20, 20, |_, _| Some(0.5))
    .place(Vec2::new(x - 20.0, -10.0), 1.0)
    .build();

  mesh
}

fn step(mover: &mut Mover, objects: &mut ObjectRegistry, mesh: Option<&NavigationMesh>, input: MoveInput, yaw: f32) {
  Movement::step(
    &LoopTime::new(Duration::from_millis(100)),
    MovementContext {
      config: &MovementConfig::default(),
      id: player_id(),
      mover,
      body: None,
      input: &input,
      heading: MovementHeading { yaw, pitch: 0.0 },
      capabilities: MovementCapabilities::default(),
      character: None,
      physics: &mut PhysicsWorld::new().expect("a world"),
      ladders: &[],
      navigation_mesh: mesh,
      objects,
      time_factor: 1.0,
      events: &mut Vec::new(),
      exertion: &mut StaminaExertion::of_creature(player_id()),
    },
  )
  .expect("a step");
}

fn place(objects: &ObjectRegistry) -> ObjectPlace {
  objects.get_place(player_id()).expect("a place")
}

#[test]
fn walks_at_the_velocity_asked_facing_the_heading_asked_apart_from_its_way() {
  let mut objects: ObjectRegistry = objects();
  let mut mover: Mover = Mover::new(MovementMode::NavWalk);
  let velocity: MoveInput = MoveInput::Velocity(Vec3::new(2.0, 0.0, 0.0));

  step(&mut mover, &mut objects, Some(&create_floor(9.0)), velocity, 0.0);
  step(&mut mover, &mut objects, Some(&create_floor(9.0)), velocity, 0.0);

  let stood: ObjectPlace = place(&objects);

  assert!(
    stood.position.abs_diff_eq(Vec3::new(0.4, 0.5, 0.0), 1e-6),
    "{}",
    stood.position
  );
  assert_eq!(stood.direction.y, 0.0);
  assert!(mover.get_velocity().abs_diff_eq(Vec3::new(2.0, 0.0, 0.0), 1e-5));
  assert_eq!(objects.get_teleports(player_id()).count, 0, "moved, never teleported");
}

#[test]
fn turns_its_record_to_the_heading_the_way_travel_faces() {
  let mut objects: ObjectRegistry = objects();
  let mut mover: Mover = Mover::new(MovementMode::NavWalk);

  step(
    &mut mover,
    &mut objects,
    None,
    MoveInput::Velocity(Vec3::ZERO),
    FRAC_PI_2,
  );

  assert_eq!(place(&objects).direction, ObjectPlace::get_facing(Vec3::X));
}

#[test]
fn moves_no_further_than_its_floor_leads_and_knows_the_velocity_it_really_had() {
  let mut objects: ObjectRegistry = objects();
  let mut mover: Mover = Mover::new(MovementMode::NavWalk);
  let velocity: MoveInput = MoveInput::Velocity(Vec3::new(2.0, 0.0, 0.0));

  for _ in 0..2 {
    step(&mut mover, &mut objects, Some(&create_floor(0.1)), velocity, 0.0);
  }

  assert!(place(&objects).position.abs_diff_eq(Vec3::new(0.1, 0.5, 0.0), 1e-5));
  assert!(
    mover.get_velocity().abs_diff_eq(Vec3::ZERO, 1e-4),
    "stopped at the end, whatever is asked"
  );
}

#[test]
fn stands_off_the_floor_without_one_and_asked_by_keys() {
  let velocity: MoveInput = MoveInput::Velocity(Vec3::new(2.0, 0.0, 0.0));
  let off: NavigationMesh = create_floor(-1.0);
  let floor: NavigationMesh = create_floor(9.0);
  let cases: [(Option<&NavigationMesh>, MoveInput); 3] = [
    (Some(&off), velocity),
    (None, velocity),
    (Some(&floor), MoveInput::Keys(MovementInputState::default())),
  ];

  for (floor, input) in cases {
    let mut objects: ObjectRegistry = objects();
    let mut mover: Mover = Mover::new(MovementMode::NavWalk);
    let before: ObjectPlace = place(&objects);

    step(&mut mover, &mut objects, floor, input, 0.0);

    assert_eq!((place(&objects), mover.get_velocity()), (before, Vec3::ZERO));
  }
}

#[test]
fn never_leaves_the_ground_as_a_body_of_no_form() {
  let mut objects: ObjectRegistry = objects();
  let mut mover: Mover = Mover::new(MovementMode::NavWalk);
  let before: ObjectPlace = place(&objects);

  mover.launch(Vec3::Y * 5.0);
  step(&mut mover, &mut objects, None, MoveInput::Velocity(Vec3::ZERO), 0.0);

  assert_eq!(place(&objects), before);
  assert_eq!(mover, Mover::new(MovementMode::NavWalk), "the launch is spent");
}
