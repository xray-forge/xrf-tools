use std::time::Duration;

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{ObjectRecord, ObjectRegistry};
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsLevel, PhysicsWorld};

use crate::camera::movement_camera::MovementCamera;
use crate::camera::movement_heading::MovementHeading;
use crate::event::movement_event::MovementEvent;
use crate::event::movement_step::MovementStep;
use crate::input::movement_action::MovementAction;
use crate::input::movement_input::MovementInput;
use crate::input::movement_input_kind::MovementInputKind;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::movement_mode::MovementMode;
use crate::mode::movement_modes::MovementModes;
use crate::mode::walk_mode::WalkMode;
use crate::mode::walk_pace::WalkPace;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_strides::WalkStrides;
use crate::movement::Movement;
use crate::movement_command::MovementCommand;
use crate::movement_context::MovementContext;
use crate::tests::fixtures::{objects, player_id};

/// Creates a world with a 40 m floor at `y = 0`, faces wound clockwise from above as in X-Ray.
fn floor() -> PhysicsWorld {
  let corner = |x: f32, z: f32| Vector3d { x, y: 0.0, z };
  let face = |vertices: [u32; 3]| LevelCformFace {
    vertices,
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };
  let geometry: LevelCformGeometry = LevelCformGeometry::new(
    vec![
      corner(-20.0, -20.0),
      corner(-20.0, 20.0),
      corner(20.0, 20.0),
      corner(20.0, -20.0),
    ],
    vec![face([0, 2, 1]), face([0, 3, 2])],
  )
  .expect("a floor");

  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the floor")).expect("a world")
}

fn press(action: MovementAction, is_pressed: bool) -> MovementCommand {
  MovementCommand::Input(MovementInput {
    at: Duration::ZERO,
    kind: MovementInputKind::Action { action, is_pressed },
  })
}

/// Steps `movement` `ticks` ticks and returns the final player record.
fn step(movement: &mut Movement, physics: &mut PhysicsWorld, ticks: usize) -> ObjectRecord {
  stepped(movement, physics, ticks).player
}

/// Walking result: final player record and emitted events.
struct Stepped {
  player: ObjectRecord,
  events: Vec<MovementEvent>,
}

/// Steps `movement` `ticks` ticks, returning the final player record and every event.
fn stepped(movement: &mut Movement, physics: &mut PhysicsWorld, ticks: usize) -> Stepped {
  let time: LoopTime = LoopTime::new(Duration::from_millis(10));
  let mut objects: ObjectRegistry = objects();
  let mut events: Vec<MovementEvent> = Vec::new();

  for _ in 0..ticks {
    movement
      .step(
        &time,
        MovementContext {
          physics: &mut *physics,
          objects: &mut objects,
          player: player_id(),
          events: &mut events,
        },
      )
      .expect("a step");
  }

  Stepped {
    player: objects
      .get_records()
      .get(player_id())
      .expect("the player's record")
      .clone(),
    events,
  }
}

/// Returns the standing eye height over the feet.
fn eye() -> f32 {
  WalkMode::default().get_eye_height(WalkStance::Standing)
}

/// Creates walking from an eye over the floor, looking along `+z`.
fn walking() -> Movement {
  walking_as(WalkMode::default())
}

/// Creates walking with `walk` settings from an eye over the floor, looking along `+z`.
fn walking_as(walk: WalkMode) -> Movement {
  Movement::new(
    MovementCamera::looking_at(Vec3::new(0.0, eye(), 0.0), Vec3::new(0.0, eye(), 1.0)),
    MovementMode::Walk,
    MovementModes {
      walk,
      ..MovementModes::default()
    },
  )
}

/// Measures the steady speed along `+z` with `actions` held.
fn measure_speed(actions: &[MovementAction]) -> f32 {
  measure_speed_of(walking(), actions)
}

/// Measures `movement`'s steady speed along `+z` with `actions` held.
fn measure_speed_of(mut movement: Movement, actions: &[MovementAction]) -> f32 {
  let mut physics: PhysicsWorld = floor();

  for action in actions {
    movement.apply(press(*action, true), ());
  }

  step(&mut movement, &mut physics, 100);

  let from: f32 = movement.get_camera().position.z;

  step(&mut movement, &mut physics, 100);

  movement.get_camera().position.z - from
}

#[test]
fn runs_walks_and_sprints_at_xrays_speeds() {
  // A tenth of `walk_accel` 11.5 times the pace's factors.
  let run: f32 = measure_speed(&[MovementAction::Forward]);
  let walk: f32 = measure_speed(&[MovementAction::Forward, MovementAction::Accel]);
  let sprint: f32 = measure_speed(&[MovementAction::Sprint, MovementAction::Forward]);
  let back: f32 = measure_speed(&[MovementAction::Back]);

  assert!((run - 2.77).abs() < 0.02, "a run of {run} m/s");
  assert!((walk - 1.15).abs() < 0.02, "a walk of {walk} m/s");
  assert!((sprint - 5.76).abs() < 0.05, "a sprint of {sprint} m/s");
  assert!((back + 1.53).abs() < 0.02, "a run back of {back} m/s");
}

#[test]
fn crouches_at_xrays_crouch_factor_and_low_with_accel_held() {
  // `crouch_coef` 0.45 of a run, and of a walk crouched low.
  let crouch: f32 = measure_speed(&[MovementAction::Down, MovementAction::Forward]);
  let low: f32 = measure_speed(&[MovementAction::Down, MovementAction::Accel, MovementAction::Forward]);

  assert!((crouch - 1.247).abs() < 0.02, "a crouch of {crouch} m/s");
  assert!((low - 0.518).abs() < 0.02, "a low crouch of {low} m/s");
}

#[test]
fn lowers_the_eye_to_the_crouched_box_and_raises_it_again() {
  let mode: WalkMode = WalkMode::default();
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  movement.apply(press(MovementAction::Down, true), ());
  step(&mut movement, &mut physics, 100);

  assert_eq!(movement.get_walk().stance, WalkStance::Crouching);
  assert!((movement.get_camera().position.y - mode.get_eye_height(WalkStance::Crouching)).abs() < 0.01);

  movement.apply(press(MovementAction::Down, false), ());
  step(&mut movement, &mut physics, 100);

  assert_eq!(movement.get_walk().stance, WalkStance::Standing);
  assert!((movement.get_camera().position.y - eye()).abs() < 0.01);
}

#[test]
fn reports_the_ground_and_pace_it_walks_at() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  movement.apply(press(MovementAction::Forward, true), ());
  step(&mut movement, &mut physics, 100);

  let footing: MovementFooting = movement.get_footing().expect("walking");

  assert_eq!(footing.ground_material, Some(0));
  assert_eq!(footing.pace, WalkPace::Run);
  assert!((footing.speed - 2.77).abs() < 0.02);

  movement.apply(MovementCommand::ToggleMode, ());
  step(&mut movement, &mut physics, 1);

  assert_eq!(movement.get_footing(), None);
}

#[test]
fn tells_a_step_each_stride_of_the_ground_walked_and_none_standing() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  // Settled on the floor, standing still: no steps.
  assert!(stepped(&mut movement, &mut physics, 50).events.is_empty());

  movement.apply(press(MovementAction::Forward, true), ());

  let ran: Stepped = stepped(&mut movement, &mut physics, 400);
  let steps: Vec<MovementStep> = ran.events.iter().map(|MovementEvent::Step(step)| *step).collect();
  let run: f32 = ran.player.position.z;

  // Running 1 m strides on material 0: about one step a metre run, each where the feet stood.
  assert!(
    (steps.len() as f32 - run / WalkStrides::get_stride(WalkPace::Run)).abs() <= 1.0,
    "{} steps over {run} m",
    steps.len()
  );
  assert!(
    steps
      .iter()
      .all(|step| step.ground_material == 0 && step.pace == WalkPace::Run)
  );
  assert!(steps.windows(2).all(|pair| pair[1].feet.z > pair[0].feet.z));
}

#[test]
fn walks_along_the_ground_however_it_looks_with_the_eye_over_the_feet() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  // Looking down at the floor walks no slower along it.
  movement.apply(MovementCommand::Face(MovementHeading { yaw: 0.0, pitch: 0.75 }), ());
  movement.apply(press(MovementAction::Forward, true), ());
  step(&mut movement, &mut physics, 200);

  let position: Vec3 = movement.get_camera().position;

  assert!(position.z > 5.0, "{position}");
  assert!((position.y - eye()).abs() < 0.05, "{position}");
  assert!(position.x.abs() < 0.01, "{position}");
}

#[test]
fn stopping_ends_a_sprint() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  movement.apply(press(MovementAction::Sprint, true), ());
  movement.apply(press(MovementAction::Forward, true), ());
  step(&mut movement, &mut physics, 10);
  assert!(movement.get_input().is_sprinting());

  movement.apply(press(MovementAction::Forward, false), ());
  step(&mut movement, &mut physics, 1);
  assert!(!movement.get_input().is_sprinting());
}

#[test]
fn falls_to_the_floor_from_where_flight_left_it() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = Movement::new(
    MovementCamera::looking_at(Vec3::new(0.0, 10.0, 0.0), Vec3::new(0.0, 10.0, 1.0)),
    MovementMode::default(),
    MovementModes::default(),
  );

  movement.apply(MovementCommand::ToggleMode, ());

  let player: ObjectRecord = step(&mut movement, &mut physics, 300);

  assert!((movement.get_camera().position.y - eye()).abs() < 0.05);
  // The player's record stands where the feet do, on the floor, not at the eye.
  assert!(player.position.y.abs() < 0.05, "{}", player.position);
  assert!(player.position.abs_diff_eq(movement.get_feet(), 1e-5));
}

#[test]
fn jumps_as_high_as_xrays_actor_and_lands_again() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();
  let mut highest: f32 = 0.0;

  step(&mut movement, &mut physics, 10);
  movement.apply(press(MovementAction::Up, true), ());
  step(&mut movement, &mut physics, 1);
  movement.apply(press(MovementAction::Up, false), ());

  for _ in 0..200 {
    step(&mut movement, &mut physics, 1);
    highest = highest.max(movement.get_camera().position.y);
  }

  // A jump at 6.85 m/s under X-Ray's gravity of 19.62 m/sÂ² rises vÂ² / 2g: 1.2 m.
  assert!((highest - eye() - 1.196).abs() < 0.06, "the eye rose to {highest}");
  assert!((movement.get_camera().position.y - eye()).abs() < 0.05);
}

#[test]
fn lets_go_of_the_actor_when_it_flies_again() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  step(&mut movement, &mut physics, 1);
  assert!(movement.get_walk().character.is_some());

  movement.apply(MovementCommand::ToggleMode, ());
  step(&mut movement, &mut physics, 1);
  assert!(movement.get_walk().character.is_none());
}

#[test]
fn sprints_sideways_but_not_backwards_alone_and_not_walking() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  movement.apply(press(MovementAction::Sprint, true), ());
  movement.apply(press(MovementAction::Forward, true), ());
  step(&mut movement, &mut physics, 10);

  // Sideways alone keeps the toggle, as X-Ray's does, though it adds no speed until forward again.
  movement.apply(press(MovementAction::Forward, false), ());
  movement.apply(press(MovementAction::Right, true), ());
  step(&mut movement, &mut physics, 10);
  assert!(movement.get_input().is_sprinting());
  assert_eq!(movement.get_footing().map(|footing| footing.pace), Some(WalkPace::Run));

  // Back alone drops it.
  movement.apply(press(MovementAction::Right, false), ());
  movement.apply(press(MovementAction::Back, true), ());
  step(&mut movement, &mut physics, 1);
  assert!(!movement.get_input().is_sprinting());

  // So does walking.
  movement.apply(press(MovementAction::Back, false), ());
  movement.apply(press(MovementAction::Sprint, true), ());
  movement.apply(press(MovementAction::Forward, true), ());
  step(&mut movement, &mut physics, 1);
  movement.apply(press(MovementAction::Accel, true), ());
  step(&mut movement, &mut physics, 1);
  assert!(!movement.get_input().is_sprinting());
}

#[test]
fn strafes_at_the_strafe_factors_standing() {
  let side = |run_strafe: f32| -> f32 {
    let mut physics: PhysicsWorld = floor();
    let mut movement: Movement = walking_as(WalkMode {
      run_strafe,
      ..WalkMode::default()
    });

    movement.apply(press(MovementAction::Right, true), ());
    step(&mut movement, &mut physics, 100);

    let from: f32 = movement.get_camera().position.x;

    step(&mut movement, &mut physics, 100);

    (movement.get_camera().position.x - from).abs()
  };

  assert!((side(1.0) - 2.77).abs() < 0.02, "a strafe of {}", side(1.0));
  assert!((side(0.5) - 1.385).abs() < 0.02, "a half strafe of {}", side(0.5));
}

#[test]
fn reads_the_trees_actor_and_keeps_it_through_noclip() {
  let file: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[actor]\nwalk_accel = 19\nrun_coef = 2.0\nrun_back_coef = 1.8\nwalk_back_coef = 0.5\nsprint_koef = 2.5\n\
     crouch_coef = 0.30\nair_control_param = 0.1\njump_speed = 6.\ncamera_height_factor = 0.92\nph_mass = 94\n\
     ph_box0_size = 0.30, 0.90, 0.30\nph_box1_size = 0.35, 0.67, 0.30\nph_box2_size = 0.35, 0.22, 0.35\n",
  )
  .expect("Call of Pripyat's [actor]");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let walk: WalkMode = WalkMode::read(&mut file.read_section("actor", &mut issues).expect("[actor]"));

  assert!(issues.is_empty(), "{issues:?}");
  assert!((walk.get_speed(walk.run) - 3.8).abs() < 1e-5);
  assert!((walk.crouch_height - 1.34).abs() < 1e-5);
  assert!((walk.character.height - 1.8).abs() < 1e-5);
  assert!((walk.walk_strafe - 1.0).abs() < 1e-5, "1 where the configs set none");

  // Flying and walking again keeps the tree's walk, not the default.
  let mut movement: Movement = walking_as(walk);

  movement.apply(MovementCommand::ToggleMode, ());
  movement.apply(MovementCommand::ToggleMode, ());

  let run: f32 = measure_speed_of(movement, &[MovementAction::Forward]);

  assert!((run - 3.8).abs() < 0.03, "a run of {run} m/s");
}

/// Creates a world of steep rough ground around `origin`: two by two 0.5 m cells whose corners lie up to 0.7 m off
/// it, most faces too steep to stand on, with a pit between them about 0.5 m under `origin + (0.1, 0, 0.8)`.
fn steep_rough_ground(origin: Vec3) -> PhysicsWorld {
  const HEIGHTS: [[f32; 3]; 3] = [
    [-0.0544, -0.692, 0.1896],
    [0.284, -0.584, -0.552],
    [-0.316, 0.6176, 0.4744],
  ];
  const SIDE: usize = HEIGHTS.len();

  let vertices: Vec<Vector3d<f32>> = (0..SIDE * SIDE)
    .map(|index: usize| {
      let (x, z): (usize, usize) = (index % SIDE, index / SIDE);

      Vector3d {
        x: origin.x + x as f32 * 0.5 - 0.5,
        y: origin.y + HEIGHTS[z][x],
        z: origin.z + z as f32 * 0.5 + 0.5,
      }
    })
    .collect();
  let face = |vertices: [usize; 3]| LevelCformFace {
    vertices: vertices.map(|vertex: usize| u32::try_from(vertex).expect("a small grid")),
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };
  // Two faces a cell, wound clockwise from above.
  let faces: Vec<LevelCformFace> = (0..(SIDE - 1) * (SIDE - 1))
    .flat_map(|cell: usize| {
      let corner: usize = cell / (SIDE - 1) * SIDE + cell % (SIDE - 1);

      [
        face([corner, corner + SIDE + 1, corner + SIDE]),
        face([corner, corner + 1, corner + SIDE + 1]),
      ]
    })
    .collect();
  let geometry: LevelCformGeometry = LevelCformGeometry::new(vertices, faces).expect("the ground");
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the ground")).expect("a world")
}

#[test]
fn stands_still_in_a_pit_of_steep_ground_far_from_the_origin() {
  // Far from the origin the pit's ground reads steep on most ticks though the actor cannot slide.
  for origin in [
    Vec3::new(100.0, 0.0, 100.0),
    Vec3::new(500.0, 20.0, -400.0),
    Vec3::new(1000.0, 0.0, 0.0),
  ] {
    let mut physics: PhysicsWorld = steep_rough_ground(origin);
    let camera: Vec3 = origin + Vec3::new(0.1, eye(), 0.8);
    let mut movement: Movement = Movement::new(
      MovementCamera::looking_at(camera, camera + Vec3::Z),
      MovementMode::Walk,
      MovementModes::default(),
    );

    step(&mut movement, &mut physics, 200);

    let mut feet: (f32, f32) = (movement.get_feet().y, movement.get_feet().y);
    let mut fall: f32 = 0.0;

    for _ in 0..1500 {
      step(&mut movement, &mut physics, 1);
      feet = (feet.0.min(movement.get_feet().y), feet.1.max(movement.get_feet().y));
      fall = fall.min(movement.get_walk().fall);
    }

    // Still to a millimetre, and never falling faster than a tick of gravity.
    assert!(
      feet.1 - feet.0 < 1e-3 && fall >= PhysicsWorld::GRAVITY.y * 0.01,
      "at {origin} the feet ranged over {feet:?} and the fall reached {fall} m/s"
    );
  }
}
