use std::time::Duration;

use xrf_collections::BTreeSet;
use xrf_game_archive::{Archived, StateEncoder, StateHandle, StateHasher, StateKeys, StateReadMode, StateReader};
use xrf_game_contract::{
  MovementAction, MovementCapabilities, MovementHeading, MovementInputKind, MovementInputState, MovementLean,
};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{CharacterControllerId, CharacterControllerSettings, PhysicsWorld};

use crate::camera::movement_camera::MovementCamera;
use crate::character_body::CharacterBody;
use crate::fall::fall_state::FallState;
use crate::input::movement_input::MovementInput;
use crate::ladder::ladder_climb::LadderClimb;
use crate::ladder::walk_ladder::WalkLadder;
use crate::mode::fly_mode::FlyMode;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::movement_mode::MovementMode;
use crate::mode::movement_modes::MovementModes;
use crate::mode::walk_pace::WalkPace;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;
use crate::mode::walk_strides::WalkStrides;
use crate::movement::Movement;
use crate::movement_config::MovementConfig;
use crate::mover::Mover;
use crate::tests::fixtures::{
  DigestChange, TestCommand, TestMover, TestWorld, assert_each_change_digests_apart, objects,
};

fn press(action: MovementAction, is_pressed: bool) -> TestCommand {
  TestCommand::Input(MovementInput {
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
          capabilities: MovementCapabilities::default(),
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
fn moves_with_each_field_of_what_walking_keeps() {
  let WalkState {
    character: _,
    stance: _,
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

        walk.character = StateHandle::Bound(
          physics
            .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
            .expect("a character"),
        );
      }),
      DigestChange::new("stance", |walk| walk.stance = WalkStance::Crouching),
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
      // Pressed and let go: nothing held, a sprint press counted.
      DigestChange::new("sprint presses", |input| {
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
  let modes: BTreeSet<u64> = [
    MovementMode::Fly,
    MovementMode::Walk,
    MovementMode::NavWalk,
    MovementMode::Falling,
    MovementMode::Down,
  ]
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

  assert_eq!((modes.len(), paces.len(), stances.len()), (5, 4, 3));
}

/// Mover and body fields are the crate's, so each reaches the digest through a command or step; the controller's input
/// and heading join it as the game digests them.
#[test]
fn moves_with_each_field_of_the_mover_and_its_controller() {
  let Mover {
    mode: _,
    velocity: _,
    launch: _,
    fall: FallState {
      left: _,
      perch: _,
      hops: _,
    },
    steady_until: _,
  } = Mover::default();
  let CharacterBody {
    camera: _,
    walk: _,
    strides: _,
    sprint: _,
    teleport: _,
  } = CharacterBody::default();
  let base: TestMover = TestMover::new(start(), MovementMode::Fly, MovementModes::default());

  assert_each_change_digests_apart(
    &base,
    &[
      DigestChange::new("camera, with its heading", |movement| {
        movement.apply(TestCommand::Pose(MovementCamera::looking_at(Vec3::X, Vec3::ZERO)));
      }),
      DigestChange::new("launch", |movement| movement.mover.launch(Vec3::Y)),
      DigestChange::new("tick it is steady until", |movement| movement.mover.steady_until = 7),
      DigestChange::new("fall, where it began", |movement| movement.mover.fall.left = Vec3::X),
      DigestChange::new("fall, its wait", |movement| movement.mover.fall.perch = 0.1),
      DigestChange::new("fall, its hops", |movement| movement.mover.fall.hops = 1),
      DigestChange::new("heading", |movement| {
        movement.apply(TestCommand::Face(MovementHeading { yaw: 1.0, pitch: 0.0 }));
      }),
      DigestChange::new("input", |movement| {
        movement.apply(press(MovementAction::Back, true));
      }),
      DigestChange::new("mode", |movement| {
        movement.apply(TestCommand::Noclip);
      }),
      DigestChange::new("velocity", |movement| movement.mover.velocity = Vec3::X),
      DigestChange::new("walk and strides, with the camera", |movement| {
        movement.apply(TestCommand::Noclip);
        walk(movement, &mut PhysicsWorld::new().expect("a world"), 1);
        movement.apply(TestCommand::Noclip);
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

  let mut pressed: TestMover = base.clone();

  pressed.apply(press(MovementAction::Sprint, true));
  pressed.apply(press(MovementAction::Sprint, false));

  let mut toggled: TestMover = pressed.clone();

  walk(&mut toggled, &mut PhysicsWorld::new().expect("a world"), 1);

  assert!(toggled.get_sprint().is_on());
  assert_ne!(
    StateHasher::hash_of(&toggled),
    StateHasher::hash_of(&pressed),
    "the body's sprint toggle, read from the press its step took"
  );

  let mut stood: TestMover = base.clone();

  stood.apply(TestCommand::Pose(start()));

  assert_eq!(
    StateHasher::hash_of(&stood),
    StateHasher::hash_of(&base),
    "a pending teleport, taken by the tick that set it, is never digested"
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

  assert!(first.get_walk().character.is_held());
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
      character: StateHandle::Bound(character),
      ..WalkState::default()
    }
  };

  assert_ne!(first.get_raw(), again.get_raw());
  assert_eq!(
    StateHasher::hash_of(&walking(first)),
    StateHasher::hash_of(&walking(again))
  );
}

/// A save keeps whether a walk holds a controller, never the engine's number: a walk read back holds it unbound for a
/// load to make again, every other field whole, digesting as the walk saved.
#[test]
fn reads_a_walk_back_whole_holding_its_controller_unbound() {
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let character: CharacterControllerId = physics
    .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
    .expect("a character");
  let walk: WalkState = WalkState {
    character: StateHandle::Bound(character),
    stance: WalkStance::CrouchingLow,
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
  let unbound: WalkState = WalkState {
    character: StateHandle::Unbound,
    ..walk
  };

  assert_eq!(read, unbound);
  assert_eq!(StateHasher::hash_of(&read), StateHasher::hash_of(&walk));
}

/// A load makes again, in its own world, the controller of every body read back holding one, in its saved stance's
/// shape, stamping no row changed; a body holding none stays without.
#[test]
fn makes_again_the_controller_a_load_read_back_unbound() {
  let config: MovementConfig = MovementConfig::default();
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let mut bodies: Store<CharacterBody, Online> = Store::default();
  let crouched: ObjectId = ObjectId::new(1, 1).expect("an id");
  let flying: ObjectId = ObjectId::new(2, 1).expect("an id");
  let mut walker: CharacterBody = CharacterBody::new(MovementCamera::facing(
    Vec3::new(0.0, 2.0, 0.0),
    MovementHeading::default(),
  ));

  walker.walk = WalkState {
    character: StateHandle::Unbound,
    stance: WalkStance::Crouching,
    eye: 1.0,
    ..WalkState::default()
  };
  bodies.insert(crouched, walker, 5);
  bodies.insert(flying, CharacterBody::new(MovementCamera::default()), 6);

  Movement::rebind(&mut physics, &mut bodies, &config).expect("rebound");

  let walk: &WalkState = bodies.get(crouched).expect("a walker").get_walk();
  let character: CharacterControllerId = walk.character.get().expect("a controller");

  assert_eq!(walk.stance, WalkStance::Crouching);
  assert!(physics.get_character(character).is_ok());
  assert_eq!(bodies.get_changed_tick(crouched), Some(5));
  assert!(!bodies.get(flying).expect("a flyer").get_walk().character.is_held());

  Movement::release(&mut physics, &mut bodies).expect("released");

  assert!(physics.get_character(character).is_err());
  assert!(!bodies.get(crouched).expect("a walker").get_walk().character.is_held());
}
