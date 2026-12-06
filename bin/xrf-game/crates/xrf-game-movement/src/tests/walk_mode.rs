use std::collections::BTreeMap;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_4, FRAC_PI_8, PI};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{ObjectRecord, ObjectRegistry};
use xrf_game_vitals::{Stamina, StaminaConfig};
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_math::Vector3d;
use xrf_math::glam::{Mat3, Vec3};
use xrf_physics::{PhysicsLevel, PhysicsWorld};

use crate::camera::movement_camera::MovementCamera;
use crate::camera::movement_heading::MovementHeading;
use crate::collision::collision_material::CollisionMaterial;
use crate::collision::collision_materials::CollisionMaterials;
use crate::event::movement_crash::MovementCrash;
use crate::event::movement_event::MovementEvent;
use crate::event::movement_jump::MovementJump;
use crate::event::movement_landing::MovementLanding;
use crate::event::movement_step::MovementStep;
use crate::hooks::movement_hooks::{MovementHooks, MovementJumpListener, MovementLandingListener};
use crate::input::movement_action::MovementAction;
use crate::input::movement_input::MovementInput;
use crate::input::movement_input_kind::MovementInputKind;
use crate::input::movement_input_state::MovementInputState;
use crate::input::movement_lean::MovementLean;
use crate::ladder::ladder_climb::LadderClimb;
use crate::ladder::movement_ladder::MovementLadder;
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
use crate::tests::fixtures::{hooks, objects, player_id};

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
  stepped_with(movement, physics, &hooks(), ticks)
}

/// Steps `movement` `ticks` ticks calling `hooks` with full stamina, returning the final player record and every event.
fn stepped_with(movement: &mut Movement, physics: &mut PhysicsWorld, hooks: &HookRegistry, ticks: usize) -> Stepped {
  stepped_in(
    movement,
    physics,
    StepWorld {
      hooks,
      stamina: &mut Stamina::default(),
      ladders: &[],
    },
    ticks,
  )
}

/// What a test's steps lend movement beyond physics: the hooks it calls, the stamina it spends and the ladders it
/// climbs.
struct StepWorld<'a> {
  hooks: &'a HookRegistry,
  stamina: &'a mut Stamina,
  ladders: &'a [MovementLadder],
}

/// Steps `movement` `ticks` ticks in `world` at a time factor of 1, returning the final player record and every event.
fn stepped_in(
  movement: &mut Movement,
  physics: &mut PhysicsWorld,
  StepWorld {
    hooks,
    stamina,
    ladders,
  }: StepWorld<'_>,
  ticks: usize,
) -> Stepped {
  let time: LoopTime = LoopTime::new(Duration::from_millis(10));
  let mut objects: ObjectRegistry = objects();
  let mut events: Vec<MovementEvent> = Vec::new();

  for _ in 0..ticks {
    movement
      .step(
        &time,
        MovementContext {
          physics: &mut *physics,
          ladders,
          objects: &mut objects,
          player: player_id(),
          look: MovementHeading::default(),
          stamina: &mut *stamina,
          time_factor: 1.0,
          hooks,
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
  let steps: Vec<MovementStep> = ran
    .events
    .iter()
    .filter_map(|event| match event {
      MovementEvent::Step(step) => Some(*step),
      _ => None,
    })
    .collect();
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
      .all(|step| step.material == 0 && step.pace == WalkPace::Run)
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
    MovementMode::Fly,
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
fn falls_with_nothing_below_no_faster_than_xrays_character_limit() {
  // Without a level there is no lowest face to fall out under.
  let mut physics: PhysicsWorld = PhysicsWorld::new().expect("a world");
  let mut movement: Movement = walking();

  // Unbounded, X-Ray's gravity would pass the physics engine's 500 m/s limit after about 25.5 s.
  step(&mut movement, &mut physics, 2700);

  let before: f32 = movement.get_camera().position.y;

  step(&mut movement, &mut physics, 100);

  let speed: f32 = before - movement.get_camera().position.y;

  assert!((speed - 150.0).abs() < 0.5, "fell at {speed} m/s");
}

#[test]
fn stands_back_where_it_last_stood_after_falling_out_of_the_level() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = Movement::new(
    MovementCamera::looking_at(Vec3::new(0.0, eye(), 15.0), Vec3::new(0.0, eye(), 16.0)),
    MovementMode::Walk,
    MovementModes::default(),
  );
  let mut lowest: f32 = 0.0;

  movement.apply(press(MovementAction::Forward, true), ());
  step(&mut movement, &mut physics, 200);
  movement.apply(press(MovementAction::Forward, false), ());

  for _ in 0..300 {
    step(&mut movement, &mut physics, 1);
    lowest = lowest.min(movement.get_feet().y);
  }

  let feet: Vec3 = movement.get_feet();

  // It ran off the floor's far edge at `z = 20` and fell below the level before standing back on the edge.
  assert!(lowest < -10.0, "fell only to {lowest}");
  assert!(
    feet.y.abs() < 0.05 && (19.0..=20.0).contains(&feet.z),
    "stands at {feet}"
  );
  assert_eq!(movement.get_walk().ground_feet, Some(feet));
}

#[test]
fn holds_an_actor_that_never_stood_once_it_falls_out_of_the_level() {
  let mut physics: PhysicsWorld = floor();
  // Created in the air beyond the floor's edge, with no ground ever under it to stand back on.
  let mut movement: Movement = Movement::new(
    MovementCamera::looking_at(Vec3::new(0.0, eye(), 30.0), Vec3::new(0.0, eye(), 31.0)),
    MovementMode::Walk,
    MovementModes::default(),
  );

  step(&mut movement, &mut physics, 300);

  let held: Vec3 = movement.get_feet();

  step(&mut movement, &mut physics, 100);

  // Out of the level it stops where it is, as monolith disables a character below the level's floor.
  assert!(held.y < -10.0, "held at {held}");
  assert_eq!(movement.get_feet(), held);
  assert_eq!(movement.get_walk().ground_feet, None);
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

/// Collects every jump and landing its hooks hear.
#[derive(Default)]
struct Heard {
  jumps: Mutex<Vec<MovementJump>>,
  landings: Mutex<Vec<MovementLanding>>,
}

impl Heard {
  /// Replaces both hooks in `hooks` with listeners keeping what they hear in a shared `Heard`.
  fn listen(hooks: &mut HookRegistry) -> Arc<Self> {
    let heard: Arc<Self> = Arc::new(Self::default());
    let jumps: Arc<Self> = Arc::clone(&heard);
    let landings: Arc<Self> = Arc::clone(&heard);

    hooks
      .replace(
        MovementHooks::ON_JUMP.name,
        Arc::new(move |_: &ObjectRegistry, jump: &MovementJump| jumps.jumps.lock().expect("a lock").push(*jump))
          as Arc<MovementJumpListener>,
      )
      .expect("replaces the jump hook");
    hooks
      .replace(
        MovementHooks::ON_LAND.name,
        Arc::new(move |_: &ObjectRegistry, landing: &MovementLanding| {
          landings.landings.lock().expect("a lock").push(*landing);
        }) as Arc<MovementLandingListener>,
      )
      .expect("replaces the landing hook");

    heard
  }
}

#[test]
fn tells_and_hooks_a_jump_and_its_landing_at_the_jumps_speed() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();
  let mut hooks: HookRegistry = hooks();
  let heard: Arc<Heard> = Heard::listen(&mut hooks);

  stepped_with(&mut movement, &mut physics, &hooks, 10);
  movement.apply(press(MovementAction::Up, true), ());
  stepped_with(&mut movement, &mut physics, &hooks, 1);
  movement.apply(press(MovementAction::Up, false), ());

  let mut landed_at: Option<usize> = None;
  let mut events: Vec<MovementEvent> = Vec::new();

  for tick in 0..200 {
    let ran: Stepped = stepped_with(&mut movement, &mut physics, &hooks, 1);

    if landed_at.is_none()
      && ran
        .events
        .iter()
        .any(|event| matches!(event, MovementEvent::Landing(_)))
    {
      landed_at = Some(tick);
      // A landing faster than 4 m/s holds a landing a tenth of a second.
      assert!(movement.get_walk().landing > 0.0);
      assert!(movement.get_walk().is_airborne_or_landing());
    }

    events.extend(ran.events);
  }

  let jumps: Vec<MovementJump> = heard.jumps.lock().expect("a lock").clone();
  let landings: Vec<MovementLanding> = heard.landings.lock().expect("a lock").clone();

  assert_eq!(jumps.len(), 1, "one jump heard");
  assert_eq!(landings.len(), 1, "one landing heard");
  assert!(events.contains(&MovementEvent::Landing(landings[0])));
  // Under X-Ray's gravity a jump at 6.85 m/s comes down near the speed it left at, about 0.7 s later.
  assert!(
    (landings[0].speed - 6.85).abs() < 0.4,
    "landed at {} m/s",
    landings[0].speed
  );
  assert!(
    landed_at.is_some_and(|tick| (60..80).contains(&tick)),
    "landed after {landed_at:?} ticks"
  );
  assert!(!movement.get_walk().is_airborne_or_landing());
}

#[test]
fn holding_jump_jumps_once_and_waits_after_landing() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();
  let count_jumps = |events: &[MovementEvent]| -> usize {
    events
      .iter()
      .filter(|event| matches!(event, MovementEvent::Jump(_)))
      .count()
  };

  stepped(&mut movement, &mut physics, 10);
  movement.apply(press(MovementAction::Up, true), ());

  // Held through the jump and long after its landing.
  assert_eq!(count_jumps(&stepped(&mut movement, &mut physics, 300).events), 1);

  // Released and pressed again, it jumps again.
  movement.apply(press(MovementAction::Up, false), ());
  stepped(&mut movement, &mut physics, 1);
  movement.apply(press(MovementAction::Up, true), ());

  assert_eq!(count_jumps(&stepped(&mut movement, &mut physics, 2).events), 1);
}

#[test]
fn tells_a_landing_after_a_fall_and_none_after_a_step_down_too_short_to_fall() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = Movement::new(
    MovementCamera::looking_at(Vec3::new(0.0, 10.0, 0.0), Vec3::new(0.0, 10.0, 1.0)),
    MovementMode::Walk,
    MovementModes::default(),
  );
  let landings: Vec<MovementLanding> = stepped(&mut movement, &mut physics, 300)
    .events
    .iter()
    .filter_map(|event| match event {
      MovementEvent::Landing(landing) => Some(*landing),
      _ => None,
    })
    .collect();
  // From feet about 8.4 m up, v = sqrt(2 g h) under X-Ray's gravity: about 18 m/s.
  let expected: f32 = (2.0 * -PhysicsWorld::GRAVITY.y * (10.0 - eye())).sqrt();

  assert_eq!(landings.len(), 1);
  assert!(
    (landings[0].speed - expected).abs() < 1.0,
    "landed at {} m/s",
    landings[0].speed
  );
  assert_eq!(landings[0].material, Some(0));

  // A drop of a few centimetres is under the fall time and lands silently.
  let mut low: Movement = Movement::new(
    MovementCamera::looking_at(Vec3::new(0.0, eye() + 0.05, 0.0), Vec3::new(0.0, eye() + 0.05, 1.0)),
    MovementMode::Walk,
    MovementModes::default(),
  );

  assert!(
    !stepped(&mut low, &mut physics, 100)
      .events
      .iter()
      .any(|event| matches!(event, MovementEvent::Landing(_)))
  );
}

/// The landings of a walking actor dropped from feet `height` metres over the floor, crashing on materials as
/// `materials` says.
fn land_from(height: f32, materials: CollisionMaterials) -> Vec<MovementLanding> {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = Movement::new(
    MovementCamera::looking_at(Vec3::new(0.0, height + eye(), 0.0), Vec3::new(0.0, height + eye(), 1.0)),
    MovementMode::Walk,
    MovementModes::default(),
  )
  .with_materials(Arc::new(materials));

  stepped(&mut movement, &mut physics, 400)
    .events
    .iter()
    .filter_map(|event| match event {
      MovementEvent::Landing(landing) => Some(*landing),
      _ => None,
    })
    .collect()
}

// Anomaly's actor crashes from 15 m/s and loses everything at 41; a material's bounce damage factor scales the speed
// the contact counts at, and a burning one makes the crash radiation.
#[test]
fn a_landing_past_the_least_crash_speed_hurts_by_its_share_of_the_way_to_the_most() {
  let burning = |bounce_damage_factor: f32| {
    CollisionMaterials::new(BTreeMap::from([(
      0,
      CollisionMaterial {
        bounce_damage_factor,
        is_injurious: true,
        ..CollisionMaterial::UNKNOWN
      },
    )]))
  };
  let high: MovementLanding = land_from(20.0, CollisionMaterials::default())[0];
  let crash: MovementCrash = high.crash.expect("a crash from 20 m");

  assert!(
    (crash.speed - high.speed).abs() < 1e-4,
    "straight down, the fall counts"
  );
  assert!((crash.power - (high.speed - 15.0) / 26.0).abs() < 1e-4, "{crash:?}");
  assert!(!crash.is_injurious);

  assert_eq!(
    land_from(4.0, CollisionMaterials::default())[0].crash,
    None,
    "about 12.5 m/s"
  );
  assert_eq!(
    land_from(20.0, burning(0.5))[0].crash,
    None,
    "about 28 m/s counted at half"
  );

  let burnt: MovementCrash = land_from(20.0, burning(2.0))[0].crash.expect("a doubled speed crashes");

  assert!(burnt.is_injurious);
  assert!((burnt.speed - high.speed * 2.0).abs() < 1e-3);
}

#[test]
fn stamina_stops_a_sprint_a_run_a_jump_and_every_move_and_sprinting_spends_it() {
  let hooks: HookRegistry = hooks();
  let speed_with = |stamina: f32, actions: &[MovementAction]| -> (f32, Stepped) {
    let mut physics: PhysicsWorld = floor();
    let mut movement: Movement = walking();
    let mut tired: Stamina = Stamina::new(StaminaConfig {
      stand_power: 0.0,
      satiety_restore: 0.0,
      walk_power: 0.0,
      jump_power: 0.0,
      ..StaminaConfig::default()
    });

    tired.set_value(stamina);

    for action in actions {
      movement.apply(press(*action, true), ());
    }

    let ran: Stepped = stepped_in(
      &mut movement,
      &mut physics,
      StepWorld {
        hooks: &hooks,
        stamina: &mut tired,
        ladders: &[],
      },
      200,
    );
    let speed: f32 = movement.get_footing().map_or(0.0, |footing| footing.speed);

    (speed, ran)
  };
  let sprint: [MovementAction; 2] = [MovementAction::Sprint, MovementAction::Forward];

  assert!((speed_with(1.0, &sprint).0 - 5.76).abs() < 0.05);
  // Limping under 0.18 neither runs nor sprints: a walk, its toggle kept.
  assert!((speed_with(0.15, &sprint).0 - 1.15).abs() < 0.02, "limping walks");
  // Under 0.0015 no key moves it.
  assert!(
    speed_with(0.001, &[MovementAction::Forward]).0 < 0.01,
    "exhausted stands"
  );
  assert!(
    !speed_with(0.05, &[MovementAction::Up])
      .1
      .events
      .iter()
      .any(|event| matches!(event, MovementEvent::Jump(_))),
    "winded does not jump"
  );

  // Sprinting spends at sprint_k over a run's cost at accel_k.
  let spent = |actions: &[MovementAction]| -> f32 {
    let mut physics: PhysicsWorld = floor();
    let mut movement: Movement = walking();
    let mut stamina: Stamina = Stamina::new(StaminaConfig {
      stand_power: 0.0,
      satiety_restore: 0.0,
      ..StaminaConfig::default()
    });

    for action in actions {
      movement.apply(press(*action, true), ());
    }

    stepped_in(
      &mut movement,
      &mut physics,
      StepWorld {
        hooks: &hooks,
        stamina: &mut stamina,
        ladders: &[],
      },
      300,
    );

    1.0 - stamina.get_value()
  };
  let config: StaminaConfig = StaminaConfig::default();
  let ratio: f32 = spent(&sprint) / spent(&[MovementAction::Forward]);

  assert!(
    (ratio - config.sprint_factor / config.run_factor).abs() < 0.1,
    "sprint over run spends {ratio}"
  );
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
fn sprints_only_running_forward_and_drops_the_toggle_otherwise() {
  let sprinting_after = |actions: &[MovementAction]| -> bool {
    let mut physics: PhysicsWorld = floor();
    let mut movement: Movement = walking();

    movement.apply(press(MovementAction::Sprint, true), ());
    movement.apply(press(MovementAction::Forward, true), ());
    step(&mut movement, &mut physics, 10);
    movement.apply(press(MovementAction::Forward, false), ());

    for action in actions {
      movement.apply(press(*action, true), ());
    }

    step(&mut movement, &mut physics, 1);

    movement.get_input().is_sprinting()
  };

  // Monolith keeps the toggle only while forward runs standing (`g_cl_CheckControls`).
  assert!(sprinting_after(&[MovementAction::Forward, MovementAction::Right]));
  assert!(!sprinting_after(&[MovementAction::Right]));
  assert!(!sprinting_after(&[MovementAction::Back]));
  assert!(!sprinting_after(&[MovementAction::Forward, MovementAction::Accel]));
  assert!(!sprinting_after(&[MovementAction::Forward, MovementAction::Down]));
}

#[test]
fn sprints_diagonally_leaning_forward_at_the_sprint_strafe_factor() {
  let sprint_right = |sprint_strafe: f32| -> Vec3 {
    let mut physics: PhysicsWorld = floor();
    let mut movement: Movement = walking_as(WalkMode {
      sprint_strafe,
      ..WalkMode::default()
    });

    movement.apply(press(MovementAction::Sprint, true), ());
    movement.apply(press(MovementAction::Forward, true), ());
    movement.apply(press(MovementAction::Right, true), ());
    step(&mut movement, &mut physics, 100);

    let from: Vec3 = movement.get_camera().position;

    step(&mut movement, &mut physics, 100);

    movement.get_camera().position - from
  };
  let full: Vec3 = sprint_right(1.0);
  let half: Vec3 = sprint_right(0.5);

  // Sideways counts half: the path leans atan(0.5) off forward, at the full sprint of 5.76 m/s.
  assert!((full.x / full.z - 0.5).abs() < 0.01, "a sprint along {full}");
  assert!((full.length() - 5.76).abs() < 0.05, "a sprint of {}", full.length());
  assert!(
    (half.length() - 2.88).abs() < 0.05,
    "a half sprint of {}",
    half.length()
  );
}

#[test]
fn strafes_at_the_strafe_factors() {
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
fn leans_while_held_rolling_the_view_and_swinging_the_eye_to_that_side() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  step(&mut movement, &mut physics, 10);
  movement.apply(press(MovementAction::LeanRight, true), ());
  step(&mut movement, &mut physics, 100);

  let camera: MovementCamera = *movement.get_camera();
  let view: MovementCamera = camera.leaned(movement.get_walk().lean_roll, movement.get_walk().eye);
  // Half the roll swings the eye on a circle of half the eye height: right along `+x` facing `+z`, and down a little.
  let radius: f32 = eye() * 0.5;
  let swing: f32 = FRAC_PI_8;

  assert_eq!(movement.get_walk().lean, Some(MovementLean::Right));
  assert!((movement.get_walk().lean_roll - FRAC_PI_4).abs() < 0.01);
  assert!(
    (camera.position.y - eye()).abs() < 0.05,
    "the eye stays upright: {}",
    camera.position
  );
  assert!((view.position.x - camera.position.x - radius * swing.sin()).abs() < 0.01);
  assert!((camera.position.y - view.position.y - radius * (1.0 - swing.cos())).abs() < 0.01);
  // The view rolls a quarter of the torso's roll, its top tipped right.
  assert!(
    (view.get_up().x - (FRAC_PI_4 * 0.25).sin()).abs() < 0.01,
    "{}",
    view.get_up()
  );
  assert!(view.get_forward().abs_diff_eq(camera.get_forward(), 1e-4));

  movement.apply(press(MovementAction::LeanRight, false), ());
  step(&mut movement, &mut physics, 100);

  assert_eq!(movement.get_walk().lean, None);
  assert!(movement.get_walk().lean_roll.abs() < 0.01);
  let upright: MovementCamera = movement.get_camera().leaned(movement.get_walk().lean_roll, eye());

  assert!(upright.position.abs_diff_eq(movement.get_camera().position, 0.01));
}

#[test]
fn walks_while_leaning_however_it_asks_to_run_or_sprint() {
  let walk: f32 = measure_speed(&[MovementAction::Forward, MovementAction::Accel]);
  let leaning: f32 = measure_speed(&[MovementAction::Forward, MovementAction::LeanLeft]);
  let sprinting: f32 = measure_speed(&[
    MovementAction::Sprint,
    MovementAction::Forward,
    MovementAction::LeanRight,
  ]);

  assert!((leaning - walk).abs() < 0.02, "a lean at {leaning} m/s");
  assert!((sprinting - walk).abs() < 0.02, "a sprinting lean at {sprinting} m/s");
}

#[test]
fn refuses_a_lean_to_both_sides_and_in_a_jump() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  step(&mut movement, &mut physics, 10);
  movement.apply(press(MovementAction::LeanLeft, true), ());
  movement.apply(press(MovementAction::LeanRight, true), ());
  step(&mut movement, &mut physics, 10);
  assert_eq!(movement.get_walk().lean, None);

  movement.apply(press(MovementAction::LeanRight, false), ());
  step(&mut movement, &mut physics, 10);
  assert_eq!(movement.get_walk().lean, Some(MovementLean::Left));

  movement.apply(press(MovementAction::Up, true), ());
  step(&mut movement, &mut physics, 5);
  assert_eq!(movement.get_walk().lean, None, "no lean rising");

  movement.apply(press(MovementAction::Up, false), ());
  step(&mut movement, &mut physics, 200);
  assert_eq!(
    movement.get_walk().lean,
    Some(MovementLean::Left),
    "a lean again on its feet"
  );
}

#[test]
fn toggles_a_lean_off_and_across_and_keeps_it_when_every_key_goes() {
  let mut input: MovementInputState = MovementInputState::default();

  input.apply(MovementInputKind::ToggleLean(MovementLean::Left));
  assert_eq!(input.get_lean(), Some(MovementLean::Left));

  input.apply(MovementInputKind::ReleaseAll);
  assert_eq!(input.get_lean(), Some(MovementLean::Left));

  input.apply(MovementInputKind::ToggleLean(MovementLean::Right));
  assert_eq!(input.get_lean(), Some(MovementLean::Right));

  input.apply(MovementInputKind::ToggleLean(MovementLean::Right));
  assert_eq!(input.get_lean(), None);
}

/// Creates a ladder 4 m high and 0.6 m wide on the floor, its 10 cm thin box grown backwards to 40 cm, its front at
/// `z = 1` facing the walking actor's start.
fn ladder() -> MovementLadder {
  MovementLadder::new(
    Vec3::new(0.0, 2.0, 1.0),
    Mat3::from_rotation_y(PI),
    Vec3::new(0.3, 2.0, 0.05),
  )
}

/// Steps `movement` `ticks` ticks with the test ladder in reach.
fn climbed(movement: &mut Movement, physics: &mut PhysicsWorld, ticks: usize) -> Stepped {
  stepped_in(
    movement,
    physics,
    StepWorld {
      hooks: &hooks(),
      stamina: &mut Stamina::default(),
      ladders: &[ladder()],
    },
    ticks,
  )
}

/// Returns how the walking actor climbs the test ladder; `None` holding none.
fn get_climb(movement: &Movement) -> Option<LadderClimb> {
  movement.get_walk().ladder.map(|ladder| ladder.climb)
}

#[test]
fn sorts_a_ladders_box_into_its_run_width_and_normal() {
  let ladder: MovementLadder = ladder();

  assert!(ladder.axis.abs_diff_eq(Vec3::new(0.0, 2.0, 0.0), 1e-5));
  assert!((ladder.side.length() - 0.3).abs() < 1e-5);
  assert!(ladder.side.abs_diff_eq(Vec3::new(-0.3, 0.0, 0.0), 1e-5));
  assert!(ladder.normal.abs_diff_eq(Vec3::new(0.0, 0.0, -0.2), 1e-5));
  assert!(ladder.center.abs_diff_eq(Vec3::new(0.0, 2.0, 1.2), 1e-5));
  assert!(ladder.get_lower_point().abs_diff_eq(Vec3::new(0.0, 0.0, 1.0), 1e-5));
  assert!(ladder.get_upper_point().abs_diff_eq(Vec3::new(0.0, 4.0, 1.0), 1e-5));
}

#[test]
fn climbs_a_ladder_walked_into_looking_at_it_without_passing_its_front() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  climbed(&mut movement, &mut physics, 10);
  movement.apply(press(MovementAction::Forward, true), ());
  climbed(&mut movement, &mut physics, 100);

  assert_eq!(get_climb(&movement), Some(LadderClimb::ClimbingUp));

  let from: Vec3 = movement.get_feet();

  climbed(&mut movement, &mut physics, 100);

  let to: Vec3 = movement.get_feet();
  // At a tenth of `walk_accel` times the climb factor, half of it up and half into the front the ladder stops.
  let rate: f32 = 11.5 * 0.5 * 0.1 * FRAC_1_SQRT_2;

  assert!(
    (to.y - from.y - rate).abs() < 0.03,
    "climbed {} m in a second",
    to.y - from.y
  );
  assert!(to.z < 1.0 - 0.2, "the feet stay before the front: {to}");
  assert_eq!(movement.get_footing().map(|footing| footing.pace), Some(WalkPace::Walk));
}

#[test]
fn holds_still_on_a_ladder_without_keys_and_climbs_down_backing_off_it() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  climbed(&mut movement, &mut physics, 10);
  movement.apply(press(MovementAction::Forward, true), ());
  climbed(&mut movement, &mut physics, 300);
  movement.apply(press(MovementAction::Forward, false), ());
  climbed(&mut movement, &mut physics, 10);

  let held: f32 = movement.get_feet().y;

  climbed(&mut movement, &mut physics, 100);
  assert!(held > 0.5, "up the ladder: {held}");
  assert!((movement.get_feet().y - held).abs() < 0.01, "no gravity on it");
  assert!(movement.get_walk().is_climbing());

  movement.apply(press(MovementAction::Back, true), ());
  climbed(&mut movement, &mut physics, 50);
  assert_eq!(get_climb(&movement), Some(LadderClimb::ClimbingDown));
  assert!(movement.get_feet().y < held);

  climbed(&mut movement, &mut physics, 600);
  assert!(
    movement.get_feet().y.abs() < 0.05,
    "down on the floor: {}",
    movement.get_feet()
  );
  assert!(!movement.get_walk().is_climbing());
}

#[test]
fn steps_off_a_ladder_sideways_and_falls_to_the_floor() {
  let mut physics: PhysicsWorld = floor();
  let mut movement: Movement = walking();

  climbed(&mut movement, &mut physics, 10);
  movement.apply(press(MovementAction::Forward, true), ());
  climbed(&mut movement, &mut physics, 300);
  movement.apply(press(MovementAction::Forward, false), ());
  movement.apply(press(MovementAction::Right, true), ());
  climbed(&mut movement, &mut physics, 2);

  assert!(matches!(get_climb(&movement), Some(LadderClimb::Departing { .. })));

  // Looking at the ladder by its foot holds it again, climbing down to the end, where it lets go.
  climbed(&mut movement, &mut physics, 300);
  assert!(
    movement.get_feet().y.abs() < 0.05,
    "fell to the floor: {}",
    movement.get_feet()
  );
}

#[test]
fn reads_the_trees_actor_and_keeps_it_through_noclip() {
  let file: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[actor]\nwalk_accel = 19\nrun_coef = 2.0\nrun_back_coef = 1.8\nwalk_back_coef = 0.5\nsprint_koef = 2.5\n\
     crouch_coef = 0.30\nclimb_coef = 0.7\nair_control_param = 0.1\njump_speed = 6.\ncamera_height_factor = 0.92\n\
     ph_mass = 94\nph_crash_speed_min = 10\nph_crash_speed_max = 30\n\
     ph_box0_size = 0.30, 0.90, 0.30\nph_box1_size = 0.35, 0.67, 0.30\nph_box2_size = 0.35, 0.22, 0.35\n",
  )
  .expect("Call of Pripyat's [actor]");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let walk: WalkMode = WalkMode::read(&mut file.read_section("actor", &mut issues).expect("[actor]"));

  assert!(issues.is_empty(), "{issues:?}");
  assert!((walk.get_speed(walk.run) - 3.8).abs() < 1e-5);
  assert!((walk.crouch_height - 1.34).abs() < 1e-5);
  assert!((walk.climb - 0.7).abs() < 1e-5);
  assert!((walk.character.height - 1.8).abs() < 1e-5);
  assert!((walk.walk_strafe - 1.0).abs() < 1e-5, "1 where the configs set none");
  assert_eq!((walk.crash_speed_min, walk.crash_speed_max), (10.0, 30.0));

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
