use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use xrf_game_contract::{
  MovementAction, MovementCapabilities, MovementHeading, MovementInputKind, StaminaActivity, StaminaExertion,
};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::camera::movement_camera::MovementCamera;
use crate::character_body::CharacterBody;
use crate::event::movement_event::MovementEvent;
use crate::input::movement_input::MovementInput;
use crate::mode::movement_mode::MovementMode;
use crate::mode::movement_modes::MovementModes;
use crate::mode::walk_mode::WalkMode;
use crate::mode::walk_stance::WalkStance;
use crate::movement::Movement;
use crate::movement_config::MovementConfig;
use crate::movement_error::MovementError;
use crate::mover::Mover;
use crate::tests::fixtures::{TestCommand, TestMover, TestWorld, objects, player_id, player_position};

/// The player's mover flying a free camera from the origin, with the default speeds.
fn flying() -> TestMover {
  TestMover::new(MovementCamera::default(), MovementMode::Fly, MovementModes::default())
}

/// The player's mover walking from 2 m over the origin, facing `+z`.
fn walking() -> TestMover {
  TestMover::new(
    MovementCamera::looking_at(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 2.0, 1.0)),
    MovementMode::Walk,
    MovementModes::default(),
  )
}

fn input(milliseconds: u64, kind: MovementInputKind) -> TestCommand {
  TestCommand::Input(MovementInput {
    at: Duration::from_millis(milliseconds),
    kind,
  })
}

fn press(milliseconds: u64, action: MovementAction, is_pressed: bool) -> TestCommand {
  input(milliseconds, MovementInputKind::Action { action, is_pressed })
}

#[test]
fn holds_what_the_player_pressed_until_released() {
  let mut movement: TestMover = flying();

  movement.apply(press(1, MovementAction::Forward, true));
  movement.apply(press(2, MovementAction::Accel, true));

  assert_eq!(
    movement
      .get_input()
      .get_axis(MovementAction::Forward, MovementAction::Back),
    1.0
  );
  assert!(movement.get_input().is_held(MovementAction::Accel));

  movement.apply(press(3, MovementAction::Back, true));
  assert_eq!(
    movement
      .get_input()
      .get_axis(MovementAction::Forward, MovementAction::Back),
    0.0
  );

  movement.apply(input(4, MovementInputKind::ReleaseAll));
  assert!(!movement.get_input().is_held(MovementAction::Forward));
  assert!(!movement.get_input().is_held(MovementAction::Accel));
}

/// Steps `movement` once over `physics`, writing the player record in `objects` and returning its events.
fn step_once(movement: &mut TestMover, physics: &mut PhysicsWorld, objects: &mut ObjectRegistry) -> Vec<MovementEvent> {
  let mut events: Vec<MovementEvent> = Vec::new();

  movement
    .step(
      &LoopTime::new(Duration::from_millis(10)),
      TestWorld {
        physics,
        ladders: &[],
        objects,
        look: MovementHeading::default(),
        capabilities: MovementCapabilities::default(),
        time_factor: 1.0,
        events: &mut events,
      },
    )
    .expect("a step");

  events
}

#[test]
fn faces_where_presentation_turned_it_and_flies_along_it() {
  let mut movement: TestMover = flying();
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let mut objects: ObjectRegistry = objects();
  let heading: MovementHeading = MovementHeading {
    yaw: FRAC_PI_2,
    pitch: 0.0,
  };

  movement.apply(TestCommand::Face(heading));
  movement.apply(press(0, MovementAction::Forward, true));
  step_once(&mut movement, &mut physics, &mut objects);

  // A quarter turn faces `+x`, and the step flew 10 cm along it at 10 m/s.
  assert!(movement.get_camera().get_forward().abs_diff_eq(Vec3::X, 1e-5));
  assert!(
    movement
      .get_camera()
      .position
      .abs_diff_eq(Vec3::new(0.1, 0.0, 0.0), 1e-5)
  );
  assert_eq!(
    objects.get_teleports(player_id()).count,
    0,
    "flown there, not stood there"
  );
  assert!(player_position(&objects).abs_diff_eq(Vec3::new(0.1, 0.0, 0.0), 1e-5));
  assert_eq!(movement.get_heading(), heading);
}

#[test]
fn faces_the_presented_heading_turned_by_the_look_and_keeps_the_heading() {
  let mut movement: TestMover = flying();
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let mut objects: ObjectRegistry = objects();
  let look: MovementHeading = MovementHeading {
    yaw: FRAC_PI_2,
    pitch: 0.0,
  };

  movement
    .step(
      &LoopTime::new(Duration::from_millis(10)),
      TestWorld {
        physics: &mut physics,
        ladders: &[],
        objects: &mut objects,
        look,
        capabilities: MovementCapabilities::default(),
        time_factor: 1.0,
        events: &mut Vec::new(),
      },
    )
    .expect("a step");

  assert!(movement.get_camera().get_forward().abs_diff_eq(Vec3::X, 1e-5));
  assert_eq!(
    movement.get_heading(),
    MovementHeading::default(),
    "presentation's heading stays its own"
  );
}

#[test]
fn stands_the_camera_where_a_command_puts_it_and_keeps_it_through_a_step() {
  let mut movement: TestMover = flying();
  let camera: MovementCamera = MovementCamera::looking_at(Vec3::new(5.0, 1.0, 2.0), Vec3::ZERO);
  let mut objects: ObjectRegistry = objects();

  movement.apply(TestCommand::Pose(camera));
  step_once(&mut movement, &mut PhysicsWorld::new().expect("a world"), &mut objects);

  assert!(movement.get_camera().position.abs_diff_eq(camera.position, 1e-5));
  assert!(
    movement
      .get_camera()
      .get_forward()
      .abs_diff_eq(camera.get_forward(), 1e-5)
  );
  // A camera stood somewhere did not move there: the player teleported, counted once however many steps follow.
  assert_eq!(objects.get_teleports(player_id()).count, 1);
  step_once(&mut movement, &mut PhysicsWorld::new().expect("a world"), &mut objects);
  assert_eq!(objects.get_teleports(player_id()).count, 1);
  // In flight the player is where the camera is.
  assert!(player_position(&objects).abs_diff_eq(camera.position, 1e-5));
}

#[test]
fn teleports_the_player_once_a_step_however_many_times_the_camera_was_stood() {
  let mut movement: TestMover = flying();
  let mut objects: ObjectRegistry = objects();
  let far: MovementCamera = MovementCamera::looking_at(Vec3::new(50.0, 1.0, 2.0), Vec3::ZERO);
  let near: MovementCamera = MovementCamera::looking_at(Vec3::new(5.0, 1.0, 2.0), Vec3::ZERO);

  movement.apply(TestCommand::Pose(far));
  movement.apply(TestCommand::Pose(near));
  step_once(&mut movement, &mut PhysicsWorld::new().expect("a world"), &mut objects);

  assert_eq!(objects.get_teleports(player_id()).count, 1);
  assert!(player_position(&objects).abs_diff_eq(near.position, 1e-5));
}

#[test]
fn moves_a_walking_actor_where_a_command_stands_the_camera() {
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let mut objects: ObjectRegistry = objects();
  let mut movement: TestMover = walking();
  let pose: MovementCamera = MovementCamera::looking_at(Vec3::new(300.0, 40.0, -120.0), Vec3::new(301.0, 40.0, -120.0));

  step_once(&mut movement, &mut physics, &mut objects);
  movement.apply(TestCommand::Pose(pose));

  let events: Vec<MovementEvent> = step_once(&mut movement, &mut physics, &mut objects);

  // Stood there and falling from there in the empty world: a step's fall is millimetres, not the 300 m crossed.
  assert!(movement.get_walk().character.is_held());
  assert!(movement.get_camera().position.distance(pose.position) < 0.01);
  assert!(
    movement
      .get_camera()
      .get_forward()
      .abs_diff_eq(pose.get_forward(), 1e-5)
  );
  assert!(player_position(&objects).distance(movement.get_feet()) < 1e-5);
  assert!(player_position(&objects).distance(pose.position) < 2.0);
  assert_eq!(objects.get_teleports(player_id()).count, 1);
  assert!(events.is_empty(), "no stride across the gap: {events:?}");
}

#[test]
fn enters_another_level_standing_on_its_arrival_leaving_the_walking_actor_behind() {
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let mut objects: ObjectRegistry = objects();
  let mut movement: TestMover = walking();
  let feet: Vec3 = Vec3::new(50.0, 1.0, 9.0);
  let eye: f32 = WalkMode::default().get_eye_height(WalkStance::Standing);

  step_once(&mut movement, &mut physics, &mut objects);
  assert!(movement.get_walk().character.is_held());

  movement.enter_level(feet, MovementHeading::default());

  // Standing on the arrival with the eye over it, facing `+z` as X-Ray's arrival does.
  assert_eq!(
    *movement.get_camera(),
    MovementCamera::facing(feet + Vec3::Y * eye, MovementHeading::default())
  );
  assert!(!movement.get_walk().character.is_held());
  assert_eq!(movement.get_mode(), MovementMode::Walk);

  // The game teleports the player to the level entered, so the next step moves its record on from there, putting the
  // walking actor into the new world on the arrival.
  step_once(&mut movement, &mut physics, &mut objects);
  assert_eq!(objects.get_teleports(player_id()).count, 0);
  assert!(movement.get_walk().character.is_held());
  assert!(player_position(&objects).distance(movement.get_feet()) < 1e-5);
  assert!(player_position(&objects).distance(feet) < 2.0);
}

#[test]
fn tells_stamina_what_the_body_did_instead_of_spending_it() {
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let mut objects: ObjectRegistry = objects();
  let mut movement: TestMover = flying();
  let flown: StaminaExertion = movement
    .step(
      &LoopTime::new(Duration::from_millis(10)),
      TestWorld {
        physics: &mut physics,
        ladders: &[],
        objects: &mut objects,
        look: MovementHeading::default(),
        capabilities: MovementCapabilities::default(),
        time_factor: 10.0,
        events: &mut Vec::new(),
      },
    )
    .expect("a step");

  // Flight costs nothing; a walking step tells its activity over the tick's game time, by the time factor.
  assert_eq!(flown, StaminaExertion::of_creature(player_id()));

  let mut movement: TestMover = walking();
  let walked: StaminaExertion = movement
    .step(
      &LoopTime::new(Duration::from_millis(10)),
      TestWorld {
        physics: &mut physics,
        ladders: &[],
        objects: &mut objects,
        look: MovementHeading::default(),
        capabilities: MovementCapabilities::default(),
        time_factor: 10.0,
        events: &mut Vec::new(),
      },
    )
    .expect("a step");

  assert_eq!(walked.activity, StaminaActivity::Standing);
  assert!((walked.game_seconds - 0.1).abs() < 1e-6);
  assert!(!walked.jumped);
}

#[test]
fn forgets_a_released_bodys_actor_in_the_physics_world() {
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let mut objects: ObjectRegistry = objects();
  let mut movement: TestMover = walking();

  step_once(&mut movement, &mut physics, &mut objects);

  let mut movers: Store<Mover, Online> = Store::default();
  let mut bodies: Store<CharacterBody, Online> = Store::default();
  let player: ObjectId = player_id();

  movers.insert(player, movement.mover.clone(), 0);
  bodies.insert(player, movement.body.clone(), 0);
  objects.release(player);

  let lifecycle: ObjectLifecycle = objects.take_lifecycle();

  Movement::forget(
    &mut physics,
    &mut objects,
    &mut movers,
    &mut bodies,
    &mut Store::default(),
    &lifecycle,
  )
  .expect("the actor removed");

  assert!(movers.is_empty() && bodies.is_empty());
  assert!(
    movement
      .get_walk()
      .character
      .get()
      .is_some_and(|character| physics.get_character(character).is_err()),
    "the walking actor left the physics world"
  );
}

/// A pose or a walk standing a walker past the physics world's frame is refused, the mover left as it was; a flyer is
/// posed there, as flying never touches the physics world.
#[test]
fn refuses_to_stand_or_walk_a_walker_outside_the_physics_world() {
  let config: MovementConfig = MovementConfig::default();
  let far: MovementCamera = MovementCamera::facing(Vec3::new(0.0, 2.0, -6000.0), MovementHeading::default());
  let mut mover: Mover = Mover::new(MovementMode::Fly);
  let mut flying: CharacterBody = CharacterBody::new(MovementCamera::default());
  let mut walking: CharacterBody = CharacterBody::new(MovementCamera::default());

  assert_eq!(flying.stand(far, MovementMode::Fly, &config), Ok(()));
  assert_eq!(flying.get_camera(), &far);
  assert!(matches!(
    mover.toggle_mode(&flying, &config),
    Err(MovementError::OutsidePhysics { feet }) if feet.z == -6000.0
  ));
  assert_eq!(mover.get_mode(), MovementMode::Fly);
  assert!(matches!(
    walking.stand(far, MovementMode::Walk, &config),
    Err(MovementError::OutsidePhysics { .. })
  ));
  assert_eq!(walking.get_camera(), &MovementCamera::default());
  assert_eq!(
    walking.stand(MovementCamera::default(), MovementMode::Walk, &config),
    Ok(())
  );
}
