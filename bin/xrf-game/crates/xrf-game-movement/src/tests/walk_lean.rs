use std::cell::RefCell;
use std::f32::consts::FRAC_PI_4;
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_contract::{MovementAction, MovementCapabilities, MovementHeading, MovementInputKind, MovementLean};
use xrf_game_loop::LoopTime;
use xrf_gamemtl::{GameMtlFile, GameMtlMaterial};
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsLevel, PhysicsWorld};

use crate::camera::movement_camera::MovementCamera;
use crate::input::movement_input::MovementInput;
use crate::mode::movement_mode::MovementMode;
use crate::mode::movement_modes::MovementModes;
use crate::mode::walk_lean::WalkLean;
use crate::mode::walk_mode::WalkMode;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;
use crate::tests::fixtures::{TestCommand, TestMover, TestWorld, objects};

const SOLID: u16 = 0;
const BUSH: u16 = 7;

/// Ticks a lean eases in or out over, to within a hundredth of a radian.
const EASED: usize = 120;

/// A flat four-cornered face of a material, its corners in order around it.
type Quad = ([Vec3; 4], u16);

/// A wall 3 m high across the actor's right at `x`, looking at it.
fn side_wall(x: f32, material: u16) -> Quad {
  (
    [
      Vec3::new(x, 0.0, 5.0),
      Vec3::new(x, 3.0, 5.0),
      Vec3::new(x, 3.0, -5.0),
      Vec3::new(x, 0.0, -5.0),
    ],
    material,
  )
}

/// A floor 40 m across at `y = 0` with `quads` standing on it.
fn build(quads: &[Quad]) -> PhysicsWorld {
  let floor: Quad = (
    [
      Vec3::new(-20.0, 0.0, -20.0),
      Vec3::new(-20.0, 0.0, 20.0),
      Vec3::new(20.0, 0.0, 20.0),
      Vec3::new(20.0, 0.0, -20.0),
    ],
    SOLID,
  );
  let mut vertices: Vec<Vector3d<f32>> = Vec::new();
  let mut faces: Vec<LevelCformFace> = Vec::new();

  for (corners, material) in [floor].iter().chain(quads) {
    let base: u32 = vertices.len() as u32;

    vertices.extend(corners.map(|corner| Vector3d::new(corner.x, corner.y, corner.z)));
    faces.extend([[0, 1, 2], [0, 2, 3]].map(|face| LevelCformFace {
      vertices: face.map(|corner| base + corner),
      material: *material,
      is_shadow_suppressed: false,
      is_wallmark_suppressed: false,
      sector: 0,
    }));
  }

  let geometry: LevelCformGeometry = LevelCformGeometry::new(vertices, faces).expect("a valid form");
  let materials: GameMtlFile = GameMtlFile::new(
    vec![GameMtlMaterial {
      flags: GameMtlMaterial::FLAG_PASSABLE,
      ..GameMtlMaterial::new(u32::from(BUSH), String::from("bush"))
    }],
    Vec::new(),
  );

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the level")).expect("a world")
}

/// Walking from the origin, looking along `+z`, its right `+x`.
fn walking() -> TestMover {
  let eye: Vec3 = Vec3::Y * WalkMode::default().get_eye_height(WalkStance::Standing);

  TestMover::new(
    MovementCamera::looking_at(eye, eye + Vec3::Z),
    MovementMode::Walk,
    MovementModes::default(),
  )
}

fn press(movement: &mut TestMover, action: MovementAction, is_pressed: bool) {
  movement.apply(TestCommand::Input(MovementInput {
    at: Duration::ZERO,
    kind: MovementInputKind::Action { action, is_pressed },
  }));
}

fn step(movement: &mut TestMover, physics: &mut PhysicsWorld, ticks: usize) {
  let time: LoopTime = LoopTime::new(Duration::from_millis(10));

  for _ in 0..ticks {
    movement
      .step(
        &time,
        TestWorld {
          physics: &mut *physics,
          ladders: &[],
          objects: &mut objects(),
          look: MovementHeading::default(),
          capabilities: MovementCapabilities::default(),
          time_factor: 1.0,
          events: &mut Vec::new(),
        },
      )
      .expect("a step");
  }
}

/// The lean of `movement` from where it stands.
fn lean_of(movement: &TestMover) -> WalkLean {
  WalkLean {
    camera: *movement.get_camera(),
    eye: movement.get_walk().eye,
    angle: FRAC_PI_4,
  }
}

/// Whether the view of `movement` leaned by `roll` is clear of the level.
fn is_clear(movement: &TestMover, physics: &PhysicsWorld, roll: f32) -> bool {
  lean_of(movement).is_clear(roll, physics).expect("a view in range")
}

/// Holds `action` at the origin of the level of `quads` until the lean has eased, and returns the roll.
fn lean_in(quads: &[Quad], action: MovementAction) -> f32 {
  let mut physics: PhysicsWorld = build(quads);
  let mut movement: TestMover = walking();

  press(&mut movement, action, true);
  step(&mut movement, &mut physics, EASED);

  movement.get_walk().lean_roll
}

fn assert_whole(roll: f32, sign: f32) {
  assert!((roll - sign * FRAC_PI_4).abs() < 0.01, "a lean of {roll}");
}

#[test]
fn leans_into_a_side_wall_as_far_as_its_view_stays_clear() {
  let mut physics: PhysicsWorld = build(&[side_wall(0.5, SOLID)]);
  let mut movement: TestMover = walking();

  press(&mut movement, MovementAction::LeanRight, true);

  for _ in 0..EASED {
    step(&mut movement, &mut physics, 1);
    assert!(is_clear(&movement, &physics, movement.get_walk().lean_roll));
  }

  let roll: f32 = movement.get_walk().lean_roll;

  assert!(roll > 0.1 && roll < FRAC_PI_4 - 0.1, "part of a lean: {roll}");
  assert!(
    !is_clear(&movement, &physics, roll + 0.02),
    "no more than a hair's breadth of it left"
  );
  assert_whole(lean_in(&[side_wall(0.5, SOLID)], MovementAction::LeanLeft), -1.0);
}

// Turned partly to a wall it touches, its upright view already reaches into it, and every small lean off it does too.
#[test]
fn leans_wholly_away_from_a_wall_it_stands_against_and_not_at_all_into_it() {
  let lean = |action: MovementAction| -> f32 {
    let mut physics: PhysicsWorld = build(&[side_wall(0.305, SOLID)]);
    let mut movement: TestMover = walking();

    movement.apply(TestCommand::Face(MovementHeading { yaw: 0.5, pitch: 0.0 }));
    step(&mut movement, &mut physics, 1);
    assert!(!is_clear(&movement, &physics, 0.0));
    assert!(!is_clear(&movement, &physics, -0.05));

    press(&mut movement, action, true);
    step(&mut movement, &mut physics, EASED);

    movement.get_walk().lean_roll
  };

  assert_whole(lean(MovementAction::LeanLeft), -1.0);
  assert_eq!(lean(MovementAction::LeanRight), 0.0);
}

#[test]
fn leans_wholly_round_a_corner_with_its_nose_to_the_wall() {
  let wall: Quad = (
    [
      Vec3::new(-5.0, 0.0, 0.305),
      Vec3::new(-5.0, 3.0, 0.305),
      Vec3::new(0.2, 3.0, 0.305),
      Vec3::new(0.2, 0.0, 0.305),
    ],
    SOLID,
  );

  assert_whole(lean_in(&[wall], MovementAction::LeanRight), 1.0);
}

// The eye sinks as it swings, by more than the view's outer corner rises as it rolls: 4 to 6 cm stay free all the way.
#[test]
fn leans_wholly_under_a_low_ceiling_looking_level() {
  let ceiling: Quad = (
    [
      Vec3::new(-5.0, 1.8, -5.0),
      Vec3::new(5.0, 1.8, -5.0),
      Vec3::new(5.0, 1.8, 5.0),
      Vec3::new(-5.0, 1.8, 5.0),
    ],
    SOLID,
  );

  assert_whole(lean_in(&[ceiling], MovementAction::LeanRight), 1.0);
  assert_whole(lean_in(&[ceiling], MovementAction::LeanLeft), -1.0);
}

#[test]
fn leans_wholly_through_a_passable_face() {
  assert_whole(lean_in(&[side_wall(0.5, BUSH)], MovementAction::LeanRight), 1.0);
}

#[test]
fn straightens_as_it_walks_into_a_wall_leaning_and_leans_again_off_it() {
  let mut physics: PhysicsWorld = build(&[side_wall(1.2, SOLID)]);
  let mut movement: TestMover = walking();

  press(&mut movement, MovementAction::LeanRight, true);
  step(&mut movement, &mut physics, EASED);
  assert_whole(movement.get_walk().lean_roll, 1.0);

  press(&mut movement, MovementAction::Right, true);

  let mut before: f32 = movement.get_walk().lean_roll;

  for _ in 0..EASED {
    step(&mut movement, &mut physics, 1);

    let roll: f32 = movement.get_walk().lean_roll;

    assert!(roll <= before + 0.01, "only ever less of a lean: {roll} after {before}");
    assert!(
      roll == 0.0 || is_clear(&movement, &physics, roll),
      "clear at every step, {roll} at {}",
      movement.get_camera().position.x
    );
    before = roll;
  }

  assert!(before < 0.05, "all but upright against the wall: {before}");

  press(&mut movement, MovementAction::Right, false);
  press(&mut movement, MovementAction::Left, true);
  step(&mut movement, &mut physics, EASED);
  assert_whole(movement.get_walk().lean_roll, 1.0);
}

#[test]
fn asks_for_room_on_the_sides_it_leans_to_alone_and_upright_for_none() {
  let asked: RefCell<Vec<MovementLean>> = RefCell::default();
  let ease = |state: &mut WalkState| -> Vec<MovementLean> {
    state
      .ease_lean(0.01, |side| -> XrfResult<f32> {
        asked.borrow_mut().push(side);

        Ok(FRAC_PI_4)
      })
      .expect("room");

    asked.take()
  };
  let mut state: WalkState = WalkState {
    eye: 1.6,
    ..WalkState::default()
  };

  assert_eq!(ease(&mut state), [], "upright");

  state.set_lean(Some(MovementLean::Right));
  assert_eq!(ease(&mut state), [MovementLean::Right]);
  state.set_lean(None);
  assert_eq!(ease(&mut state), [MovementLean::Right], "straightening");
  state.set_lean(Some(MovementLean::Left));
  state.lean_roll = 0.5;
  assert_eq!(
    ease(&mut state),
    [MovementLean::Left, MovementLean::Right],
    "changing sides, rolled to the old one yet"
  );

  state.set_lean(None);
  state.lean_roll = 0.0009;
  assert_eq!(ease(&mut state), [], "as good as upright");
}
