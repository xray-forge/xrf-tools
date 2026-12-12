//! Creatures that walk as the world animates them: placed animated, playing the cycle the loop's motion names from the
//! tick it began on and at its rate, a stalker's legs, torso and head apart, and every cycle held still while the game
//! is paused.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_animation::{CreatureCycle, CreatureKind, CreatureMotion};
use xrf_game_combat::ViewState;
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopSession, LoopSnapshots, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementInputState, MovementMode, WalkStance};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;
use xrf_world::{
  WorldHostCycle, WorldObjectFrame, WorldObjectKey, WorldObjectMobility, WorldObjectProvider, WorldObjectRead,
};

use crate::state::game_frame::GameFrame;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_pose::GamePose;
use crate::state::game_state::GameState;
use crate::tests::fixtures;
use crate::visual::game_creature_cycles::GameCreatureCycles;
use crate::visual::game_object_provider::GameObjectProvider;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Loop tick length, as the game runs it.
const TICK: Duration = Duration::from_millis(10);

/// One creature in slot 0.
fn creature() -> Arc<GameObjectVisuals> {
  Arc::new(GameObjectVisuals::new([GameObjectVisual {
    id: ObjectId::of_index(0),
    visual: Arc::from("creature"),
    pose: None,
    group: None,
    mobility: WorldObjectMobility::Movable,
  }]))
}

fn frame(tick: u64, motion: Option<CreatureMotion>) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    state: GameFrame {
      camera: MovementCamera::default(),
      view: ViewState::default(),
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
        position: Vec3::ZERO,
        direction: Vec3::ZERO,
        holder: None,
        teleports: 0,
        motion,
        visual: None,
        class: ClsId::SmDogS,
      }],
      level_entered: 0,
      graph_level: None,
      player: ObjectId::of_index(99),
      active_item: None,
      weapon: None,
      condition: None,
      inventory: GameInventoryFrame::default(),
      searchable: Vec::new(),
      looked_at: None,
    },
  }
}

/// A motion of `kind` and `cycle` begun on tick 40 at `rate`.
fn motion(kind: CreatureKind, cycle: CreatureCycle, rate: f32) -> Option<CreatureMotion> {
  Some(CreatureMotion::begin(kind, cycle, (40, rate)))
}

/// The cycles creature `visuals` play for `motion`, as `frames` publishes it: each motion, rate and start.
fn read_cycles(
  frames: &Arc<LoopSnapshots<GameFrame>>,
  visuals: Arc<GameObjectVisuals>,
  motion: Option<CreatureMotion>,
) -> Vec<(String, f32, u64)> {
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(frames), visuals);
  let start: Instant = Instant::now();
  let mut frame_read: WorldObjectFrame = WorldObjectFrame::default();

  frames.publish(start, frame(41, motion.clone()));
  frames.publish(start + TICK, frame(42, motion));
  provider.read(start + TICK + TICK / 2, None, &mut frame_read);

  frame_read
    .cycles
    .into_iter()
    .map(|cycle| (cycle.motion.to_string(), cycle.rate, cycle.play))
    .collect()
}

fn read_walked(motion: Option<CreatureMotion>) -> Vec<(String, f32, u64)> {
  read_cycles(&Arc::new(LoopSnapshots::default()), creature(), motion)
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
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), creature());
  let mut read: WorldObjectFrame = WorldObjectFrame::default();

  frames.publish(
    Instant::now(),
    frame(1, motion(CreatureKind::Monster, CreatureCycle::Walk, 1.0)),
  );

  assert!(matches!(
    provider.read(Instant::now(), None, &mut read),
    WorldObjectRead::Changed { .. }
  ));
  assert!(read.objects[0].is_animated);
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
    (dead.as_ref().expect("a motion"), false),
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
      Arc::default(),
      motion(CreatureKind::Monster, CreatureCycle::Walk, 1.0)
    )
    .is_empty()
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
    read_cycles(
      game_loop.get_snapshots(),
      creature(),
      motion(CreatureKind::Monster, CreatureCycle::Walk, 1.5)
    ),
    cycles(&[("stand_walk_fwd_0", 0.0, 40)])
  );
}
