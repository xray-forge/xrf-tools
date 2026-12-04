//! Creatures that walk as the world animates them: placed animated, standing, walking or running by their speed over
//! the tick between the two latest frames, a stalker's legs, torso and head apart, a monster's cycle scaled to its
//! speed, and every cycle held still while the game is paused.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopSession, LoopSnapshots, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementInputState, MovementMode, WalkStance};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_world::{WorldHostCycle, WorldHostObject, WorldObjectMobility, WorldObjectProvider, WorldObjectRead};

use crate::state::game_frame::GameFrame;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_pose::GamePose;
use crate::state::game_state::GameState;
use crate::tests::fixtures;
use crate::visual::game_creature_gait::GameCreatureGait;
use crate::visual::game_creature_kind::GameCreatureKind;
use crate::visual::game_object_provider::GameObjectProvider;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Loop tick length, as the game runs it.
const TICK: Duration = Duration::from_millis(10);

/// One creature in slot 0 of `kind`, walking at 2 m/s and running at 6 m/s.
fn walker(kind: GameCreatureKind) -> Arc<GameObjectVisuals> {
  Arc::new(GameObjectVisuals::new([GameObjectVisual {
    id: ObjectId::of_index(0),
    visual: Arc::from("creature"),
    pose: None,
    group: None,
    offset: Vec3::ZERO,
    mobility: WorldObjectMobility::Movable,
    gait: Some(GameCreatureGait {
      kind,
      walk_speed: 2.0,
      run_speed: 6.0,
    }),
  }]))
}

fn frame(tick: u64, x: f32) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    state: GameFrame {
      camera: MovementCamera::default(),
      teleports: 0,
      held: MovementInputState::default(),
      feet: Vec3::ZERO,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      lean: 0.0,
      control: 0.0,
      gait: None,
      ground: None,
      time_of_day: 0.0,
      elapsed: 0,
      time_factor: 1.0,
      poses: vec![GamePose {
        id: ObjectId::of_index(0),
        position: Vec3::new(x, 0.0, 0.0),
        direction: Vec3::ZERO,
        holder: None,
        teleports: 0,
        is_navigating: true,
        is_takeable: false,
      }],
      level_entered: 0,
      graph_level: None,
      player: ObjectId::of_index(0),
      active_item: None,
      weapon: None,
    },
  }
}

/// The cycles `kind` plays having moved `metres` over one tick, as `frames` publishes the two ticks.
fn read_cycles(frames: &Arc<LoopSnapshots<GameFrame>>, kind: GameCreatureKind, metres: f32) -> Vec<(String, f32)> {
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(frames), walker(kind));
  let start: Instant = Instant::now();
  let mut cycles: Vec<WorldHostCycle> = Vec::new();

  frames.publish(start, frame(1, 0.0));
  frames.publish(start + TICK, frame(2, metres));
  provider.read_cycles(start + TICK + TICK / 2, &mut cycles);

  cycles
    .into_iter()
    .map(|cycle| (cycle.motion.to_string(), (cycle.rate * 1000.0).round() / 1000.0))
    .collect()
}

fn read_moving(kind: GameCreatureKind, metres: f32) -> Vec<(String, f32)> {
  read_cycles(&Arc::new(LoopSnapshots::default()), kind, metres)
}

fn cycles(expected: &[(&str, f32)]) -> Vec<(String, f32)> {
  expected
    .iter()
    .map(|(motion, rate)| (String::from(*motion), *rate))
    .collect()
}

#[test]
fn places_a_creature_that_walks_animated() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::new(LoopSnapshots::default());
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), walker(GameCreatureKind::Monster));
  let mut objects: Vec<WorldHostObject> = Vec::new();

  frames.publish(Instant::now(), frame(1, 0.0));

  assert!(matches!(
    provider.read(Instant::now(), None, &mut objects),
    WorldObjectRead::Changed { .. }
  ));
  assert!(objects[0].is_animated);
}

#[test]
fn plays_a_monster_standing_walking_or_running_by_its_speed_scaled_to_its_sections() {
  assert_eq!(
    read_moving(GameCreatureKind::Monster, 0.0),
    cycles(&[("stand_idle_0", 1.0)])
  );
  assert_eq!(
    read_moving(GameCreatureKind::Monster, 0.03),
    cycles(&[("stand_walk_fwd_0", 1.5)])
  );
  assert_eq!(
    read_moving(GameCreatureKind::Monster, 0.05),
    cycles(&[("stand_run_fwd_0", 0.833)])
  );
}

#[test]
fn plays_a_slow_monsters_cycle_half_again_as_fast() {
  // 0.5 m/s against a 2 m/s walk is a quarter, played at three quarters.
  assert_eq!(
    read_moving(GameCreatureKind::Monster, 0.005),
    cycles(&[("stand_walk_fwd_0", 0.75)])
  );
}

#[test]
fn plays_a_stalkers_legs_torso_and_head_apart_at_their_own_speed() {
  assert_eq!(
    read_moving(GameCreatureKind::Stalker, 0.0),
    cycles(&[("norm_idle_0", 1.0), ("norm_torso_0_idle_0", 1.0), ("head_idle_0", 1.0)])
  );
  assert_eq!(
    read_moving(GameCreatureKind::Stalker, 0.05),
    cycles(&[
      ("norm_run_fwd_0", 1.0),
      ("norm_torso_0_run_0", 1.0),
      ("head_idle_0", 1.0)
    ])
  );
}

#[test]
fn holds_every_cycle_still_while_the_game_is_paused() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game_loop: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), fixtures::state()),
    clock,
    LoopSession {
      paused_by: Some(GamePauseReason::DEVELOPER),
      ..LoopSession::default()
    },
  )
  .expect("the loop starts");

  assert_eq!(
    read_cycles(game_loop.get_snapshots(), GameCreatureKind::Monster, 0.03),
    cycles(&[("stand_walk_fwd_0", 0.0)])
  );
}
