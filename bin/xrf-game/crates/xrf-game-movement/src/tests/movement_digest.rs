use std::collections::BTreeSet;
use std::time::Duration;

use xrf_game_loop::LoopTime;
use xrf_game_objects::{Archived, ObjectRegistry, StateEncoder, StateHasher, StateKeys, StateReadMode, StateReader};
use xrf_game_vitals::Stamina;
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{CharacterControllerId, CharacterControllerSettings, PhysicsWorld};

use crate::camera::movement_camera::MovementCamera;
use crate::camera::movement_heading::MovementHeading;
use crate::input::movement_action::MovementAction;
use crate::input::movement_input::MovementInput;
use crate::input::movement_input_kind::MovementInputKind;
use crate::input::movement_input_state::MovementInputState;
use crate::input::movement_lean::MovementLean;
use crate::ladder::ladder_climb::LadderClimb;
use crate::ladder::walk_ladder::WalkLadder;
use crate::mode::fly_mode::FlyMode;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::movement_mode::MovementMode;
use crate::mode::movement_modes::MovementModes;
use crate::mode::walk_mode::WalkMode;
use crate::mode::walk_pace::WalkPace;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;
use crate::mode::walk_strides::WalkStrides;
use crate::movement_command::MovementCommand;
use crate::mover::Mover;
use crate::tests::fixtures::{DigestChange, TestMover, TestWorld, assert_each_change_digests_apart, objects};

fn press(action: MovementAction, is_pressed: bool) -> MovementCommand {
  MovementCommand::Input(MovementInput {
    at: Duration::ZERO,
    kind: MovementInputKind::Action { action, is_pressed },
  })
}

/// Test start camera: two metres up, facing `+z`.
fn start() -> MovementCamera {
  MovementCamera::looking_at(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 2.0, 1.0))
}

/// Creates a walking step's footing at `x`.
fn footing(x: f32) -> MovementFooting {
  MovementFooting {
    feet: Vec3::new(x, 0.0, 0.0),
    ground_material: Some(1),
    passable_material: None,
    pace: WalkPace::Run,
    speed: 4.0,
  }
}

/// Walks `movement` forward `ticks` steps in `physics` over the test registry.
fn walk(movement: &mut TestMover, physics: &mut PhysicsWorld, ticks: usize) {
  let mut objects: ObjectRegistry = objects();

  for _ in 0..ticks {
    movement
      .step(
        &LoopTime::new(Duration::from_millis(10)),
        TestWorld {
          physics,
          ladders: &[],
          objects: &mut objects,
          look: MovementHeading::default(),
          stamina: &Stamina::default(),
          time_factor: 1.0,
          events: &mut Vec::new(),
        },
      )
      .expect("a step");
  }
}

#[test]
fn moves_with_each_field_of_the_camera_and_heading() {
  let MovementCamera {
    position: _,
    rotation: _,
  } = start();
  let MovementHeading { yaw: _, pitch: _ } = MovementHeading::default();

  assert_each_change_digests_apart(
    &start(),
    &[
      DigestChange::new("position", |camera| camera.position = Vec3::X),
      DigestChange::new("rotation", |camera| camera.rotation = Quat::from_rotation_y(1.0)),
    ],
  );
  assert_each_change_digests_apart(
    &MovementHeading::default(),
    &[
      DigestChange::new("yaw", |heading| heading.yaw = 1.0),
      DigestChange::new("pitch", |heading| heading.pitch = 0.5),
    ],
  );
}

#[test]
fn moves_with_each_field_of_the_modes() {
  let FlyMode { speed: _, boost: _ } = FlyMode::default();
  let MovementModes { fly: _, walk: _ } = MovementModes::default();
  let WalkMode {
    walk_accel: _,
    run: _,
    run_back: _,
    walk_back: _,
    sprint: _,
    crouch: _,
    climb: _,
    walk_strafe: _,
    run_strafe: _,
    sprint_strafe: _,
    air_control: _,
    jump_speed: _,
    crouch_height: _,
    low_height: _,
    eye_factor: _,
    eye_speed: _,
    lean_angle: _,
    crash_speed_min: _,
    crash_speed_max: _,
    character:
      CharacterControllerSettings {
        height: _,
        radius: _,
        mass: _,
        max_slope_degrees: _,
        step_up: _,
      },
  } = WalkMode::default();

  assert_each_change_digests_apart(
    &FlyMode::default(),
    &[
      DigestChange::new("speed", |fly| fly.speed = 1.0),
      DigestChange::new("boost", |fly| fly.boost = 1.0),
    ],
  );
  assert_each_change_digests_apart(
    &MovementModes::default(),
    &[
      DigestChange::new("fly", |modes| modes.fly.speed = 1.0),
      DigestChange::new("walk", |modes| modes.walk.run = 1.0),
    ],
  );
  assert_each_change_digests_apart(
    &WalkMode::default(),
    &[
      DigestChange::new("walk accel", |walk| walk.walk_accel = 1.0),
      DigestChange::new("run", |walk| walk.run = 1.0),
      DigestChange::new("run back", |walk| walk.run_back = 1.0),
      DigestChange::new("walk back", |walk| walk.walk_back = 1.0),
      DigestChange::new("sprint", |walk| walk.sprint = 1.0),
      DigestChange::new("crouch", |walk| walk.crouch = 1.0),
      DigestChange::new("climb", |walk| walk.climb = 1.0),
      DigestChange::new("walk strafe", |walk| walk.walk_strafe = 0.5),
      DigestChange::new("run strafe", |walk| walk.run_strafe = 0.5),
      DigestChange::new("sprint strafe", |walk| walk.sprint_strafe = 0.5),
      DigestChange::new("air control", |walk| walk.air_control = 1.0),
      DigestChange::new("jump speed", |walk| walk.jump_speed = 1.0),
      DigestChange::new("crouch height", |walk| walk.crouch_height = 1.0),
      DigestChange::new("low height", |walk| walk.low_height = 1.0),
      DigestChange::new("eye factor", |walk| walk.eye_factor = 1.0),
      DigestChange::new("eye speed", |walk| walk.eye_speed = 1.0),
      DigestChange::new("lean angle", |walk| walk.lean_angle = 0.5),
      DigestChange::new("least crash speed", |walk| walk.crash_speed_min = 1.0),
      DigestChange::new("most crash speed", |walk| walk.crash_speed_max = 1.0),
      DigestChange::new("character height", |walk| walk.character.height = 1.0),
      DigestChange::new("character radius", |walk| walk.character.radius = 1.0),
      DigestChange::new("character mass", |walk| walk.character.mass = 1.0),
      DigestChange::new("character slope", |walk| walk.character.max_slope_degrees = 1.0),
      DigestChange::new("character step up", |walk| walk.character.step_up = 1.0),
    ],
  );
}

#[test]
fn moves_with_each_field_of_what_walking_keeps() {
  let WalkState {
    character: _,
    stance: _,
    ground_velocity: _,
    fall: _,
    air_time: _,
    is_falling: _,
    landing: _,
    jump_wait: _,
    is_jump_latched: _,
    lean: _,
    lean_roll: _,
    control: _,
    ladder: _,
    eye: _,
    footing: _,
    ground_feet: _,
  } = WalkState::default();
  let MovementFooting {
    feet: _,
    ground_material: _,
    passable_material: _,
    pace: _,
    speed: _,
  } = footing(0.0);

  assert_each_change_digests_apart(
    &WalkState::default(),
    &[
      DigestChange::new("character", |walk| {
        let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");

        walk.character = Some(
          physics
            .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
            .expect("a character"),
        );
      }),
      DigestChange::new("stance", |walk| walk.stance = WalkStance::Crouching),
      DigestChange::new("ground velocity", |walk| walk.ground_velocity = Vec3::X),
      DigestChange::new("fall", |walk| walk.fall = -1.0),
      DigestChange::new("air time", |walk| walk.air_time = 0.1),
      DigestChange::new("falling", |walk| walk.is_falling = true),
      DigestChange::new("landing", |walk| walk.landing = 0.1),
      DigestChange::new("jump wait", |walk| walk.jump_wait = 0.3),
      DigestChange::new("jump latch", |walk| walk.is_jump_latched = true),
      DigestChange::new("lean", |walk| walk.lean = Some(MovementLean::Left)),
      DigestChange::new("lean roll", |walk| walk.lean_roll = 0.1),
      DigestChange::new("control", |walk| walk.control = 11.5),
      DigestChange::new("ladder", |walk| {
        walk.ladder = Some(WalkLadder {
          index: 0,
          climb: LadderClimb::Touching,
        });
      }),
      DigestChange::new("eye", |walk| walk.eye = 1.6),
      DigestChange::new("footing", |walk| walk.footing = Some(footing(0.0))),
      DigestChange::new("ground feet", |walk| walk.ground_feet = Some(Vec3::X)),
    ],
  );
  assert_each_change_digests_apart(
    &footing(0.0),
    &[
      DigestChange::new("feet", |footing| footing.feet = Vec3::X),
      DigestChange::new("ground material", |footing| footing.ground_material = None),
      DigestChange::new("passable material", |footing| footing.passable_material = Some(2)),
      DigestChange::new("pace", |footing| footing.pace = WalkPace::Walk),
      DigestChange::new("speed", |footing| footing.speed = 1.0),
    ],
  );
}

/// Strides and input keep their fields private, so each changes through play.
#[test]
fn moves_with_each_field_of_the_strides_and_the_input() {
  let mut strides: WalkStrides = WalkStrides::default();

  strides.take(Some(&footing(0.3)));

  assert_each_change_digests_apart(
    &strides,
    &[
      DigestChange::new("feet", |strides| {
        *strides = WalkStrides::default();
        strides.take(Some(&footing(0.5)));
      }),
      // Back and forth to where they stood: the feet are where they were, a stride's way walked.
      DigestChange::new("walked", |strides| {
        strides.take(Some(&footing(0.0)));
        strides.take(Some(&footing(0.3)));
      }),
    ],
  );
  assert_each_change_digests_apart(
    &MovementInputState::default(),
    &[
      DigestChange::new("held", |input| {
        input.apply(MovementInputKind::Action {
          action: MovementAction::Forward,
          is_pressed: true,
        });
      }),
      // Pressed and let go: nothing held, sprinting on.
      DigestChange::new("sprinting", |input| {
        for is_pressed in [true, false] {
          input.apply(MovementInputKind::Action {
            action: MovementAction::Sprint,
            is_pressed,
          });
        }
      }),
      DigestChange::new("toggled lean", |input| {
        input.apply(MovementInputKind::ToggleLean(MovementLean::Right));
      }),
    ],
  );
}

#[test]
fn tells_every_variant_of_a_mode_pace_and_stance_apart() {
  let modes: BTreeSet<u64> = [MovementMode::Fly, MovementMode::Walk]
    .iter()
    .map(StateHasher::hash_of)
    .collect();
  let paces: BTreeSet<u64> = [WalkPace::Walk, WalkPace::Run, WalkPace::Sprint, WalkPace::Crouch]
    .iter()
    .map(StateHasher::hash_of)
    .collect();
  let stances: BTreeSet<u64> = [WalkStance::Standing, WalkStance::Crouching, WalkStance::CrouchingLow]
    .iter()
    .map(StateHasher::hash_of)
    .collect();

  assert_eq!((modes.len(), paces.len(), stances.len()), (2, 4, 3));
}

/// Mover fields are the crate's, so each reaches the digest through a command or step; the controller's input and
/// heading join it as the game digests them.
#[test]
fn moves_with_each_field_of_the_mover_and_its_controller() {
  let Mover {
    camera: _,
    mode: _,
    walk: _,
    strides: _,
    is_teleported: _,
  } = Mover::default();
  let base: TestMover = TestMover::new(start(), MovementMode::Fly, MovementModes::default());

  assert_each_change_digests_apart(
    &base,
    &[
      DigestChange::new("camera, with its heading and its teleport", |movement| {
        movement.apply(MovementCommand::SetCamera(MovementCamera::looking_at(
          Vec3::X,
          Vec3::ZERO,
        )));
      }),
      DigestChange::new("heading", |movement| {
        movement.apply(MovementCommand::Face(MovementHeading { yaw: 1.0, pitch: 0.0 }));
      }),
      DigestChange::new("input", |movement| {
        movement.apply(press(MovementAction::Back, true));
      }),
      DigestChange::new("mode", |movement| {
        movement.apply(MovementCommand::ToggleMode);
      }),
      // Stood where it stands: only the teleport changes.
      DigestChange::new("teleport", |movement| {
        movement.apply(MovementCommand::SetCamera(start()));
      }),
      DigestChange::new("walk and strides, with the camera", |movement| {
        movement.apply(MovementCommand::ToggleMode);
        walk(movement, &mut PhysicsWorld::new().expect("a world"), 1);
        movement.apply(MovementCommand::ToggleMode);
      }),
    ],
  );
  assert_eq!(
    StateHasher::hash_of(&base),
    StateHasher::hash_of(&TestMover::new(
      start(),
      MovementMode::Fly,
      MovementModes {
        fly: FlyMode { speed: 1.0, boost: 1.0 },
        ..MovementModes::default()
      }
    )),
    "the modes are the game's static data, never digested"
  );
}

/// A walking actor's id includes its world, so the same walk in two worlds is never `==`, but the digest takes only
/// whether there is a controller and agrees.
#[test]
fn digests_the_same_walk_in_two_physics_worlds_alike() {
  let walked = || -> TestMover {
    let mut movement: TestMover = TestMover::new(start(), MovementMode::Walk, MovementModes::default());

    movement.apply(press(MovementAction::Forward, true));
    walk(&mut movement, &mut PhysicsWorld::new().expect("a world"), 30);

    movement
  };
  let first: TestMover = walked();
  let second: TestMover = walked();

  assert!(first.get_walk().character.is_some());
  assert_ne!(first, second);
  assert_eq!(StateHasher::hash_of(&first), StateHasher::hash_of(&second));
}

/// A world never repeats a controller's number, so the controller a load makes again holds another one; the walk still
/// digests the same, or a loaded game could never digest as the one saved.
#[test]
fn digests_a_controller_made_again_in_its_world_as_the_first() {
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let settings: CharacterControllerSettings = CharacterControllerSettings::default();
  let first: CharacterControllerId = physics.create_character(&settings, Vec3::ZERO).expect("a character");

  physics.remove_character(first).expect("a removal");

  let again: CharacterControllerId = physics.create_character(&settings, Vec3::ZERO).expect("a character");
  let walking = |character: CharacterControllerId| -> WalkState {
    WalkState {
      character: Some(character),
      ..WalkState::default()
    }
  };

  assert_ne!(first.get_raw(), again.get_raw());
  assert_eq!(
    StateHasher::hash_of(&walking(first)),
    StateHasher::hash_of(&walking(again))
  );
}

/// A save never holds a controller, which a load makes again: a walk read back is the walk without it, every other
/// field whole, its digest differing only in whether it holds one.
#[test]
fn reads_a_walk_back_whole_but_its_controller_which_a_load_makes_again() {
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let character: CharacterControllerId = physics
    .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
    .expect("a character");
  let walk: WalkState = WalkState {
    character: Some(character),
    stance: WalkStance::CrouchingLow,
    ground_velocity: Vec3::new(1.0, 0.0, -2.0),
    lean: Some(MovementLean::Right),
    ladder: Some(WalkLadder {
      index: 3,
      climb: LadderClimb::Departing {
        from: Vec3::ONE,
        seconds: 0.25,
      },
    }),
    ground_feet: Some(Vec3::Y),
    ..WalkState::default()
  };
  let keys: StateKeys<'_> = StateKeys::default();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  walk.write(&mut encoder);

  let bytes: Vec<u8> = encoder.finish().expect("a save");
  let read: WalkState = StateReader::new(&bytes, StateReadMode::Strict, &keys)
    .and_then(|mut reader| reader.read_whole())
    .expect("a walk");
  let without: WalkState = WalkState {
    character: None,
    ..walk
  };

  assert_eq!(read, without);
  assert_eq!(StateHasher::hash_of(&read), StateHasher::hash_of(&without));
}
