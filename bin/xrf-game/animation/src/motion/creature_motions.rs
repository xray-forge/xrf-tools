use std::convert::Infallible;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectRecord, ObjectTable, StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::gait::creature_gait::CreatureGait;
use crate::gait::creature_gaits::CreatureGaits;
use crate::gait::creature_kind::CreatureKind;
use crate::motion::creature_cycle::CreatureCycle;
use crate::motion::creature_motion::CreatureMotion;
use crate::motion::creature_motions_context::CreatureMotionsContext;
use crate::motion::creature_stride::CreatureStride;

/// Creature motions, a game loop system: chooses the cycle each online stalker and monster whose section walks plays,
/// by how fast it moved over the step, and keeps when it began and how fast it plays, so presentation and hits sample
/// the same motion on every run. Stepped after every system that moves creatures.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatureMotions {
  motions: ObjectTable<CreatureMotion>,
  /// Where each creature stood at the last step.
  strides: ObjectTable<CreatureStride>,
  gaits: Arc<CreatureGaits>,
}

impl CreatureMotions {
  /// Speed below which a creature stands, in metres a second. X-Ray's stalker stands below `EPS_L`; a creature
  /// settling on the ground creeps faster than that between two ticks, so this is wider.
  pub const STANDING_SPEED: f32 = 0.1;

  /// Rate below which a monster's cycle plays half again as fast, `CControlAnimationBase::update_anim_speed`.
  pub const SLOW_MONSTER_RATE: f32 = 0.5;

  /// Creates motions for the creature sections whose gaits `gaits` names.
  pub fn new(gaits: Arc<CreatureGaits>) -> Self {
    Self {
      motions: ObjectTable::default(),
      strides: ObjectTable::default(),
      gaits,
    }
  }

  /// Returns the motion of creature `id`; `None` for one that is offline or does not walk.
  pub fn get_motion(&self, id: ObjectId) -> Option<&CreatureMotion> {
    self.motions.get(id)
  }

  pub fn get_motions(&self) -> &ObjectTable<CreatureMotion> {
    &self.motions
  }

  /// Returns the cycle a creature of `kind` and `gait` plays moving at `speed` metres a second, and its rate: standing
  /// below [`Self::STANDING_SPEED`], else walking up to halfway between its walking and running speeds, else running.
  /// A stalker plays at rate 1; a monster at its speed over its section's, half again as fast below
  /// [`Self::SLOW_MONSTER_RATE`], as `CControlAnimationBase` scales it.
  pub fn choose_cycle((kind, gait): (CreatureKind, &CreatureGait), speed: f32) -> (CreatureCycle, f32) {
    let cycle: CreatureCycle = if speed < Self::STANDING_SPEED {
      CreatureCycle::Idle
    } else if speed < f32::midpoint(gait.walk_speed, gait.run_speed) {
      CreatureCycle::Walk
    } else {
      CreatureCycle::Run
    };
    let rate: f32 = match (kind, cycle) {
      (CreatureKind::Stalker, _) | (CreatureKind::Monster, CreatureCycle::Idle) => 1.0,
      (CreatureKind::Monster, CreatureCycle::Walk) => speed / gait.walk_speed,
      (CreatureKind::Monster, CreatureCycle::Run) => speed / gait.run_speed,
    };
    let rate: f32 = if rate < Self::SLOW_MONSTER_RATE {
      rate + Self::SLOW_MONSTER_RATE
    } else {
      rate
    };

    (cycle, rate)
  }

  /// Returns how far `record` stands from `position` in the level's plane.
  fn get_plane_distance(record: &ObjectRecord, position: Vec3) -> f32 {
    let moved: Vec3 = record.position - position;

    Vec3::new(moved.x, 0.0, moved.z).length()
  }
}

impl StateDigest for CreatureMotions {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      motions,
      strides,
      // Read once from the configs at the game's start and shared, never written during a game.
      gaits: _,
    } = self;

    motions.digest(hasher);
    strides.digest(hasher);
  }
}

impl LoopSystem for CreatureMotions {
  /// No external commands: creatures' moves choose their cycles.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = CreatureMotionsContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Measures each walking creature's speed in the level's plane since the last step, zero for one new or placed, and
  /// begins its cycle again where it changes or keeps it at the new rate.
  fn step(&mut self, time: &LoopTime, CreatureMotionsContext { objects }: CreatureMotionsContext<'_>) -> XrfResult<()> {
    let seconds: f32 = time.step.as_secs_f32();

    for (id, _) in objects.get_online().iter() {
      let Some(record) = objects.get_records().get(id) else {
        continue;
      };
      let Some((kind, gait)) = CreatureKind::of_class(&record.class).zip(self.gaits.get(&record.section)) else {
        continue;
      };
      let stride: CreatureStride = CreatureStride {
        position: record.position,
        teleports: objects.get_teleports(id),
      };
      let speed: f32 = match self.strides.insert(id, stride) {
        Some(last) if last.teleports == stride.teleports && seconds > 0.0 => {
          Self::get_plane_distance(record, last.position) / seconds
        }
        _ => 0.0,
      };
      let (cycle, rate): (CreatureCycle, f32) = Self::choose_cycle((kind, gait), speed);

      match self.motions.get_mut(id) {
        Some(motion) if motion.kind == kind && motion.cycle == cycle => motion.set_rate(rate, (time.tick, time.step)),
        _ => {
          self
            .motions
            .insert(id, CreatureMotion::begin(kind, cycle, (time.tick, rate)));
        }
      }
    }

    Ok(())
  }

  /// Drops the rows of objects released or taken offline.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    self.motions.forget_offline(lifecycle);
    self.motions.forget(lifecycle);
    self.strides.forget_offline(lifecycle);
    self.strides.forget(lifecycle);
  }
}
