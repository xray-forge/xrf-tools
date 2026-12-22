//! Creatures that walk as the world animates them: placed animated, playing the cycle the loop's motion names from the
//! tick it began on and at its rate, a stalker's legs, torso and head apart, and every cycle held still while the game
//! is paused.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_animation::{CreatureCycle, CreatureKind, CreatureMotion};
use xrf_game_contract::{MovementInputState, ViewState};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopSession, LoopSnapshots, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementMode, WalkStance};
use xrf_game_objects::{ObjectId, ObjectTeleports};
use xrf_game_state::fixtures::fixture_states;
use xrf_game_state::{GameArrivalObject, GameFrame, GamePauseReason, GamePose, GameState};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;
use xrf_world::{
  WorldHostCycle, WorldObjectFrame, WorldObjectKey, WorldObjectModel, WorldObjectProvider, WorldObjectRead,
};

use crate::visual::game_creature_cycles::GameCreatureCycles;
use crate::visual::game_object_provider::GameObjectProvider;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Loop tick length, as the game runs it.
const TICK: Duration = Duration::from_millis(10);

/// The visual the dog in slot 0 wears.
const CREATURE: Option<&str> = Some("creature");

/// The frame of `tick` with a dog in slot 0 in `motion`, wearing `visual`.
fn frame(tick: u64, motion: Option<CreatureMotion>, visual: Option<&str>) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    restores: 0,
    state: GameFrame {
      camera: MovementCamera::default(),
      view: ViewState::default(),
      teleports: ObjectTeleports::default(),
      held: MovementInputState::default(),
      feet: Vec3::ZERO,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      lean: 0.0,
      control: 0.0,
      gait: None,
      is_limping: false,
      ground: None,
      time_of_day: 0.0,
      elapsed: 0,
      elapsed_per_tick: 10,
      time_factor: 1.0,
      poses: vec![GamePose {
        id: ObjectId::of_index(0),
        position: Vec3::ZERO,
        direction: Vec3::ZERO,
        holder: None,
        teleports: ObjectTeleports::default(),
        motion,
        bones: None,
        visual: visual.map(Arc::from),
        class: ClsId::SmDogS,
      }],
      level_entered: 0,
      graph_level: None,
      player: ObjectId::of_index(99),
      hand: None,
    },
  }
}

/// A motion of `kind` and `cycle` begun on tick 40 at `rate`.
fn motion(kind: CreatureKind, cycle: CreatureCycle, rate: f32) -> Option<CreatureMotion> {
  Some(CreatureMotion::begin(kind, cycle, 40, rate))
}

/// The cycles a dog wearing `visual` plays for `motion`, as `frames` publishes it: each motion, rate and start.
fn read_cycles(
  frames: &Arc<LoopSnapshots<GameFrame>>,
  visual: Option<&str>,
  motion: Option<CreatureMotion>,
) -> Vec<(String, f32, u64)> {
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(frames), Arc::default());
  let start: Instant = Instant::now();
  let mut frame_read: WorldObjectFrame = WorldObjectFrame::default();

  frames.publish(start, frame(41, motion.clone(), visual));
  frames.publish(start + TICK, frame(42, motion, visual));
  provider.read(start + TICK + TICK / 2, None, &mut frame_read);

  frame_read
    .cycles
    .into_iter()
    .map(|cycle| (cycle.motion.to_string(), cycle.rate, cycle.play))
    .collect()
}

fn read_walked(motion: Option<CreatureMotion>) -> Vec<(String, f32, u64)> {
  read_cycles(&Arc::new(LoopSnapshots::default()), CREATURE, motion)
}

fn cycles(expected: &[(&str, f32, u64)]) -> Vec<(String, f32, u64)> {
  expected
    .iter()
    .map(|(motion, rate, play)| (String::from(*motion), *rate, *play))
    .collect()
}

#[test]
fn places_a_creature_that_walks_animated() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::new(LoopSnapshots::default());
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), Arc::default());
  let mut read: WorldObjectFrame = WorldObjectFrame::default();

  frames.publish(
    Instant::now(),
    frame(1, motion(CreatureKind::Monster, CreatureCycle::Walk, 1.0), CREATURE),
  );

  assert!(matches!(
    provider.read(Instant::now(), None, &mut read),
    WorldObjectRead::Changed { .. }
  ));
  assert!(read.objects[0].model.is_animated);
}

// A creature read ahead where a jump arrives is named the model it stands as once online, so it finds that model read.
#[test]
fn names_a_creature_coming_online_the_model_it_walks_as() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::new(LoopSnapshots::default());
  let visuals: Arc<GameObjectVisuals> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), Arc::clone(&visuals));
  let mut read: WorldObjectFrame = WorldObjectFrame::default();

  frames.publish(
    Instant::now(),
    frame(1, motion(CreatureKind::Monster, CreatureCycle::Walk, 1.0), CREATURE),
  );
  provider.read(Instant::now(), None, &mut read);

  let online: WorldObjectModel = read.objects[0].model.clone();
  let arriving: GameArrivalObject = GameArrivalObject {
    id: ObjectId::of_index(0),
    visual: Arc::from("creature"),
    class: ClsId::SmDogS,
    is_animated: true,
  };

  assert_eq!(visuals.name_arrival(&arriving), Some(online));
}

#[test]
fn plays_a_monsters_cycle_at_the_motions_rate_from_its_start() {
  assert_eq!(
    read_walked(motion(CreatureKind::Monster, CreatureCycle::Idle, 1.0)),
    cycles(&[("stand_idle_0", 1.0, 40)])
  );
  assert_eq!(
    read_walked(motion(CreatureKind::Monster, CreatureCycle::Walk, 1.5)),
    cycles(&[("stand_walk_fwd_0", 1.5, 40)])
  );
  assert_eq!(
    read_walked(motion(CreatureKind::Monster, CreatureCycle::Run, 0.75)),
    cycles(&[("stand_run_fwd_0", 0.75, 40)])
  );
}

#[test]
fn plays_a_stalkers_legs_torso_and_head_apart_the_head_through_every_cycle() {
  assert_eq!(
    read_walked(motion(CreatureKind::Stalker, CreatureCycle::Idle, 1.0)),
    cycles(&[
      ("norm_idle_0", 1.0, 40),
      ("norm_torso_0_idle_0", 1.0, 40),
      ("head_idle_0", 1.0, 0)
    ])
  );
  assert_eq!(
    read_walked(motion(CreatureKind::Stalker, CreatureCycle::Run, 1.0)),
    cycles(&[
      ("norm_run_fwd_0", 1.0, 40),
      ("norm_torso_0_run_0", 1.0, 40),
      ("head_idle_0", 1.0, 0)
    ])
  );
}

#[test]
fn plays_a_death_motion_alone_from_its_start_with_its_kinds_fallback() {
  let dead: Option<CreatureMotion> = motion(CreatureKind::Stalker, CreatureCycle::Death(Arc::from("fall")), 1.0);
  let mut cued: Vec<WorldHostCycle> = Vec::new();

  assert_eq!(read_walked(dead.clone()), cycles(&[("fall", 1.0, 40)]));

  GameCreatureCycles::new().append(
    WorldObjectKey::new(0),
    dead.as_ref().expect("a motion"),
    false,
    &mut cued,
  );

  assert_eq!(
    cued.iter().map(|cycle| cycle.fallback.as_deref()).collect::<Vec<_>>(),
    [Some("norm_death_0")]
  );
}

#[test]
fn plays_nothing_without_a_motion_or_for_a_creature_drawn_as_nothing() {
  assert!(read_walked(None).is_empty());
  assert!(
    read_cycles(
      &Arc::new(LoopSnapshots::default()),
      None,
      motion(CreatureKind::Monster, CreatureCycle::Walk, 1.0)
    )
    .is_empty()
  );
}

#[test]
fn holds_every_cycle_still_while_the_game_is_paused() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game_loop: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), fixture_states::state()),
    clock,
    LoopSession {
      paused_by: Some(GamePauseReason::DEVELOPER),
      ..LoopSession::default()
    },
  )
  .expect("the loop starts");

  assert_eq!(
    read_cycles(
      game_loop.get_snapshots(),
      CREATURE,
      motion(CreatureKind::Monster, CreatureCycle::Walk, 1.5)
    ),
    cycles(&[("stand_walk_fwd_0", 0.0, 40)])
  );
}
