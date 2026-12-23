use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use xrf_game_contract::{MoveInput, MovementCapabilities, MovementHeading, MovementInputState, StaminaExertion};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectPlace, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::floor::nav_floor::NavFloor;
use crate::floor::nav_floor_location::NavFloorLocation;
use crate::mode::movement_mode::MovementMode;
use crate::movement::Movement;
use crate::movement_config::MovementConfig;
use crate::movement_context::MovementContext;
use crate::mover::Mover;
use crate::tests::fixtures::{objects, player_id};

/// A floor half a metre up that ends at `x`, every point on node 7; nothing stands on it past its end.
struct TestFloor {
  end: f32,
}

impl NavFloor for TestFloor {
  fn walk(&self, from: Vec3, _: Option<u32>, to: Vec3) -> Option<NavFloorLocation> {
    (from.x <= self.end).then_some(NavFloorLocation {
      position: Vec3::new(to.x.min(self.end), 0.5, to.z),
      level_vertex: 7,
    })
  }

  fn find_standing(&self, _: Vec3) -> Option<NavFloorLocation> {
    None
  }

  fn find_landing(&self, _: Vec3) -> Option<NavFloorLocation> {
    None
  }

  fn find_below(&self, _: Vec3, _: f32) -> Vec<NavFloorLocation> {
    Vec::new()
  }
}

/// Steps `mover` a tenth of a second over `floor`, asked `input` and to face `yaw`.
fn step(mover: &mut Mover, objects: &mut ObjectRegistry, floor: Option<&dyn NavFloor>, input: MoveInput, yaw: f32) {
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
      floor,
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

  step(&mut mover, &mut objects, Some(&TestFloor { end: 9.0 }), velocity, 0.0);
  step(&mut mover, &mut objects, Some(&TestFloor { end: 9.0 }), velocity, 0.0);

  let stood: ObjectPlace = place(&objects);

  // Along +x while facing +z, on the floor's ground and node.
  assert!(
    stood.position.abs_diff_eq(Vec3::new(0.4, 0.5, 0.0), 1e-6),
    "{}",
    stood.position
  );
  assert_eq!((stood.direction.y, stood.level_vertex), (0.0, Some(7)));
  assert!(mover.get_velocity().abs_diff_eq(Vec3::new(2.0, 0.0, 0.0), 1e-5));
  assert_eq!(objects.get_teleports(player_id()).count, 0, "moved, never teleported");
}

#[test]
fn turns_its_record_to_the_heading_the_way_travel_faces() {
  let mut objects: ObjectRegistry = objects();
  let mut mover: Mover = Mover::new(MovementMode::NavWalk);

  // A quarter turn from `+z` towards `+x`, standing.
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
    step(&mut mover, &mut objects, Some(&TestFloor { end: 0.1 }), velocity, 0.0);
  }

  assert_eq!(place(&objects).position, Vec3::new(0.1, 0.5, 0.0));
  assert_eq!(
    mover.get_velocity(),
    Vec3::ZERO,
    "stopped at the end, whatever is asked"
  );
}

#[test]
fn stands_off_the_floor_without_one_and_asked_by_keys() {
  let velocity: MoveInput = MoveInput::Velocity(Vec3::new(2.0, 0.0, 0.0));
  let off: TestFloor = TestFloor { end: -1.0 };
  let floor: TestFloor = TestFloor { end: 9.0 };
  let cases: [(Option<&dyn NavFloor>, MoveInput); 3] = [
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
