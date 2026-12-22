use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_animation_envelope::{AnimationEnvelope, AnimationKey, AnimationShape};
use xrf_anm::{AnmChannel, AnmFile};
use xrf_collections::BTreeMap;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{MovementAction, MovementHeading, MovementInputKind, MovementInputState, ViewState};
use xrf_game_loop::LoopFrame;
use xrf_game_movement::{MovementCamera, MovementMode, WalkPace, WalkStance};
use xrf_game_objects::{ObjectId, ObjectTeleports};
use xrf_game_state::GameFrame;
use xrf_math::glam::Vec3;
use xrf_physics::GroundState;

use crate::view::camera_effects::game_camera_effects::GameCameraEffects;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;
use crate::view::camera_effects::game_move_effect::GameMoveEffect;

/// Seconds between drawn frames.
const FRAME: f32 = 1.0 / 60.0;

/// The actor's walking control acceleration in m/s².
const WALK_CONTROL: f32 = 11.5;

#[test]
fn keeps_the_default_head_bob_and_says_so_where_bobbing_effector_is_missing() {
  let file: ConfigFile = ConfigFile::parse("system.ltx", "[actor]\n").expect("the config reads");
  let mut issues: ConfigIssues = ConfigIssues::default();

  assert_eq!(
    GameHeadBobConfig::of_system(&file, &mut issues),
    GameHeadBobConfig::default()
  );
  assert_eq!(
    issues.iter().map(ToString::to_string).collect::<Vec<String>>(),
    vec!["system.ltx [bobbing_effector]: is missing"]
  );
}

#[test]
fn bobs_the_view_only_while_the_keys_move_the_actor_fading_in_and_out() {
  let mut effects: GameCameraEffects = GameCameraEffects::new(GameCameraEffectsConfig::default());
  let camera: MovementCamera = upright();

  for tick in 0..30 {
    assert_eq!(effects.apply(&camera, &walk_frame(tick, &[], 0.0), FRAME), camera);
  }

  let mut highest: f32 = 0.0;

  for tick in 30..90 {
    let bobbed: MovementCamera = effects.apply(
      &camera,
      &walk_frame(tick, &[MovementAction::Forward], WALK_CONTROL),
      FRAME,
    );

    assert!(bobbed.position.y >= camera.position.y, "the bob only lifts the eye");
    highest = highest.max(bobbed.position.y - camera.position.y);
  }

  let swing: f32 = GameHeadBobConfig::default().run_amplitude;

  assert!(highest > swing * 0.5 && highest <= swing + 1e-6, "rose by {highest}");

  // A fifth of a second after stopping, the bob has faded out.
  for tick in 90..103 {
    effects.apply(&camera, &walk_frame(tick, &[], 0.0), FRAME);
  }

  assert_eq!(effects.apply(&camera, &walk_frame(103, &[], 0.0), FRAME), camera);
}

#[test]
fn bobs_less_and_slower_crouched_and_holds_still_while_paused() {
  let mut effects: GameCameraEffects = GameCameraEffects::new(GameCameraEffectsConfig::default());
  let camera: MovementCamera = upright();
  let mut highest: f32 = 0.0;

  for tick in 0..120 {
    let mut frame: LoopFrame<GameFrame> = walk_frame(tick, &[MovementAction::Forward], WALK_CONTROL);

    frame.state.stance = WalkStance::Crouching;
    frame.state.gait = Some(WalkPace::Crouch);
    highest = highest.max(effects.apply(&camera, &frame, FRAME).position.y - camera.position.y);
  }

  assert!(highest <= GameHeadBobConfig::default().run_amplitude * 0.75 + 1e-6);

  let at: Instant = Instant::now();

  assert_eq!(
    effects.advance_to(at, false),
    0.0,
    "the first run has nothing to run on from"
  );
  assert_eq!(effects.advance_to(at + Duration::from_millis(500), true), 0.0);
  assert!((effects.advance_to(at + Duration::from_secs(1), false) - 0.5).abs() < 1e-6);
}

/// A walk swings by the limp settings while the actor limps, else by the walk settings.
#[test]
fn bobs_by_its_limp_only_while_limping() {
  let camera: MovementCamera = upright();
  let rise = |is_limping: bool| -> f32 {
    let mut effects: GameCameraEffects = GameCameraEffects::new(GameCameraEffectsConfig::default());

    (0..120).fold(0.0, |highest: f32, tick| {
      let mut frame: LoopFrame<GameFrame> = walk_frame(tick, &[MovementAction::Forward], WALK_CONTROL);

      frame.state.gait = Some(WalkPace::Walk);
      frame.state.is_limping = is_limping;
      highest.max(effects.apply(&camera, &frame, FRAME).position.y - camera.position.y)
    })
  };
  let config: GameHeadBobConfig = GameHeadBobConfig::default();

  assert!((rise(false) - config.walk_amplitude).abs() < 1e-4);
  assert!((rise(true) - config.limp_amplitude).abs() < 1e-4);
}

#[test]
fn plays_a_move_animation_as_a_move_starts_on_the_ground_once_until_it_ends() {
  let mut effects: GameCameraEffects = GameCameraEffects::new(GameCameraEffectsConfig {
    head_bob: GameHeadBobConfig {
      walk_amplitude: 0.0,
      run_amplitude: 0.0,
      ..GameHeadBobConfig::default()
    },
    moves: BTreeMap::from([(GameMoveEffect::StrafeLeft, Arc::new(raising_motion()))]),
  });
  let camera: MovementCamera = upright();
  let strafe: [MovementAction; 1] = [MovementAction::Left];

  // Off the ground, a move starting plays nothing.
  let mut airborne: LoopFrame<GameFrame> = walk_frame(0, &strafe, WALK_CONTROL);

  airborne.state.ground = Some(GroundState::InAir);
  assert_eq!(effects.apply(&camera, &airborne, FRAME), camera);

  effects.apply(&camera, &walk_frame(1, &[], 0.0), FRAME);

  let moved: MovementCamera = effects.apply(&camera, &walk_frame(2, &strafe, WALK_CONTROL), 0.5);
  let strength: f32 = WALK_CONTROL / 70.0;

  // Half a second in, the motion has lifted the eye half a metre, at the push's share of all of it.
  assert!(
    (moved.position.y - camera.position.y - 0.5 * strength).abs() < 1e-4,
    "{moved:?}"
  );

  // Played out after its second, it holds no more, and the move held on does not start it again.
  effects.apply(&camera, &walk_frame(3, &strafe, WALK_CONTROL), 0.6);
  assert_eq!(
    effects.apply(&camera, &walk_frame(4, &strafe, WALK_CONTROL), FRAME),
    camera
  );
}

#[test]
fn tells_the_moves_a_frame_makes_in_order_opposite_keys_cancelling() {
  let both: LoopFrame<GameFrame> = walk_frame(
    0,
    &[MovementAction::Left, MovementAction::Right, MovementAction::Forward],
    1.0,
  );
  let mut sprint: LoopFrame<GameFrame> = walk_frame(0, &[MovementAction::Forward, MovementAction::Right], 1.0);

  sprint.state.gait = Some(WalkPace::Sprint);

  assert_eq!(GameMoveEffect::of_frame(&both.state), [GameMoveEffect::Forward]);
  assert_eq!(
    GameMoveEffect::of_frame(&sprint.state),
    [
      GameMoveEffect::Sprint,
      GameMoveEffect::StrafeRight,
      GameMoveEffect::Forward
    ]
  );
}

/// Returns an upright camera 1.6 m over the origin.
fn upright() -> MovementCamera {
  MovementCamera::facing(Vec3::new(0.0, 1.6, 0.0), MovementHeading::default())
}

/// Creates the frame of `tick` with the actor walking on the ground, `held` keys held, pushed at `control` m/s².
fn walk_frame(tick: u64, held: &[MovementAction], control: f32) -> LoopFrame<GameFrame> {
  let mut input: MovementInputState = MovementInputState::default();

  for action in held {
    input.apply(MovementInputKind::Action {
      action: *action,
      is_pressed: true,
    });
  }

  LoopFrame {
    tick,
    restores: 0,
    state: GameFrame {
      camera: upright(),
      view: ViewState::default(),
      teleports: ObjectTeleports::default(),
      held: input,
      feet: Vec3::ZERO,
      mode: MovementMode::Walk,
      stance: WalkStance::Standing,
      lean: 0.0,
      control,
      gait: Some(WalkPace::Run),
      is_limping: false,
      ground: Some(GroundState::OnGround),
      time_of_day: 0.0,
      elapsed: 0,
      elapsed_per_tick: 10,
      time_factor: 1.0,
      poses: Vec::new(),
      level_entered: 0,
      graph_level: None,
      player: ObjectId::of_index(0),
      hand: None,
    },
  }
}

/// A motion of one second at 30 frames a second lifting the camera a metre a second, along its own up.
fn raising_motion() -> AnmFile {
  let mut channels: [AnimationEnvelope; 6] = Default::default();

  channels[AnmChannel::PositionY.get_index()] = AnimationEnvelope {
    keys: [(0.0, 0.0), (1.0, 1.0)]
      .into_iter()
      .map(|(time, value)| AnimationKey {
        value,
        time,
        shape: AnimationShape::Linear,
        ..AnimationKey::default()
      })
      .collect(),
    ..AnimationEnvelope::default()
  };

  AnmFile {
    name: String::new(),
    frame_start: 0,
    frame_end: 30,
    fps: 30.0,
    version: AnmFile::CURRENT_VERSION,
    channels,
  }
}
