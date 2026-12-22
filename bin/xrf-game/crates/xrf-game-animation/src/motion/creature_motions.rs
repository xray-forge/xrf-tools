use std::sync::Arc;

use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::gait::creature_gait::CreatureGait;
use crate::gait::creature_kind::CreatureKind;
use crate::motion::animation_config::AnimationConfig;
use crate::motion::creature_cycle::CreatureCycle;
use crate::motion::creature_motion::CreatureMotion;
use crate::motion::creature_motions_context::CreatureMotionsContext;
use crate::motion::creature_stride::CreatureStride;
use crate::motion::motion_lead::MotionLead;
use crate::state::animation_stores::AnimationStores;

/// Creature motions, a game loop system over the world's `AnimationStores`: chooses the cycle each online stalker and
/// monster whose section walks plays, by how fast it moved over the step or the death motion it fell by, and keeps
/// when it began and how fast it plays, so presentation and hits sample the same motion on every run. Stepped after
/// every system that moves creatures.
#[derive(Debug)]
pub struct CreatureMotions;

impl CreatureMotions {
  /// Speed below which a creature stands, in metres a second. X-Ray's stalker stands below `EPS_L`; a creature
  /// settling on the ground creeps faster than that between two ticks, so this is wider.
  pub const STANDING_SPEED: f32 = 0.1;

  /// Rate below which a monster's cycle plays half again as fast, `CControlAnimationBase::update_anim_speed`.
  pub const SLOW_MONSTER_RATE: f32 = 0.5;

  /// Draw domain of a death motion, keyed by the creature and the tick it died on.
  pub const DEATH_DOMAIN: u64 = RandomAddress::domain("animation.death");

  /// Measures each walking creature's speed in the level's plane since the last step, zero for one new or placed, and
  /// begins its cycle again where it changes or keeps it at the new rate. A dead creature begins a death motion at rate
  /// 1 on the tick it is first seen dead and keeps it, the motion holding its last frame, offline too. One another
  /// system leads plays what that asks instead, dead or not.
  pub fn step(
    time: &LoopTime,
    CreatureMotionsContext {
      config,
      stores,
      objects,
      find_lead,
      seed,
    }: CreatureMotionsContext<'_>,
  ) {
    let AnimationStores {
      motions,
      corpses,
      strides,
    } = stores;
    let seconds: f32 = time.step.as_secs_f32();

    for (id, _) in objects.get_online().iter() {
      let Some(record) = objects.get_records().get(id) else {
        continue;
      };
      let Some((kind, gait)) = config.find_gait(&record.class, &record.section) else {
        continue;
      };
      let stride: CreatureStride = CreatureStride {
        position: record.position,
        teleports: objects.get_teleports(id).count,
      };
      let last: Option<CreatureStride> = strides.insert(id, stride, time.tick);
      let current: Option<&CreatureMotion> = motions.get(id).filter(|motion| motion.kind == kind);
      let lead: Option<MotionLead> = find_lead(id);

      if lead == Some(MotionLead::Hold) {
        if current.is_none() {
          let motion: CreatureMotion = corpses
            .remove(id)
            .filter(|motion| motion.kind == kind)
            .unwrap_or_else(|| CreatureMotion::begin(kind, CreatureCycle::Idle, time.tick, 0.0));

          motions.insert(id, motion, time.tick);
        }

        if motions.get(id).is_some_and(|motion| !motion.is_held())
          && let Some(mut motion) = motions.get_mut(id, time.tick)
        {
          motion.set_rate(0.0, time.tick, time.step);
        }

        continue;
      }

      if objects
        .get_creatures()
        .get(id)
        .is_some_and(|creature| !creature.is_alive())
      {
        if current.is_none_or(|motion| !motion.cycle.is_death()) {
          let motion: CreatureMotion = match corpses.remove(id).filter(|motion| motion.kind == kind) {
            Some(fallen) => fallen,
            None => {
              let cycle: CreatureCycle =
                CreatureCycle::Death(Self::choose_death(config, kind, &record.section, seed, id, time.tick));

              CreatureMotion::begin(kind, cycle, time.tick, 1.0)
            }
          };

          motions.insert(id, motion, time.tick);
        }

        continue;
      }

      corpses.remove(id);

      let speed: f32 = match last {
        Some(last) if last.teleports == stride.teleports && seconds > 0.0 => {
          Self::get_plane_distance(record, last.position) / seconds
        }
        _ => 0.0,
      };
      let (cycle, rate): (CreatureCycle, f32) = match lead {
        Some(MotionLead::Stagger(motion)) => (CreatureCycle::Stagger(motion), 1.0),
        Some(MotionLead::Stand | MotionLead::Hold) => (CreatureCycle::Idle, 1.0),
        None => Self::choose_cycle(kind, gait, speed),
      };

      match current {
        Some(motion) if motion.cycle == cycle => {
          if motion.rate != rate
            && let Some(mut motion) = motions.get_mut(id, time.tick)
          {
            motion.set_rate(rate, time.tick, time.step);
          }
        }
        _ => {
          motions.insert(id, CreatureMotion::begin(kind, cycle, time.tick, rate), time.tick);
        }
      }
    }
  }

  /// Returns the death motion creature `id` of `kind` and section `section` falls by on `tick`: one of its section's
  /// drawn evenly (`rnd_motion::motion`'s `Random.randI(0, size)`), else its kind's own.
  fn choose_death(
    config: &AnimationConfig,
    kind: CreatureKind,
    section: &str,
    seed: u64,
    id: ObjectId,
    tick: u64,
  ) -> Arc<str> {
    let motions: &[Arc<str>] = config.deaths.get(section);

    if motions.is_empty() {
      return Arc::from(kind.get_death_motion());
    }

    let mut random: RandomStream = RandomStream::new(
      seed,
      RandomAddress {
        domain: Self::DEATH_DOMAIN,
        entity: id.get_raw(),
        step: tick,
        ordinal: 0,
      },
    );
    let index: usize = usize::try_from(random.below(motions.len() as u64)).unwrap_or_default();

    motions
      .get(index)
      .map_or_else(|| Arc::from(kind.get_death_motion()), Arc::clone)
  }

  /// Returns the cycle a creature of `kind` and `gait` plays moving at `speed` metres a second, and its rate: standing
  /// below [`Self::STANDING_SPEED`], else walking up to halfway between its walking and running speeds, else running.
  /// A stalker plays at rate 1; a monster at its speed over its section's, half again as fast below
  /// [`Self::SLOW_MONSTER_RATE`], as `CControlAnimationBase` scales it.
  pub fn choose_cycle(kind: CreatureKind, gait: &CreatureGait, speed: f32) -> (CreatureCycle, f32) {
    let cycle: CreatureCycle = if speed < Self::STANDING_SPEED {
      CreatureCycle::Idle
    } else if speed < f32::midpoint(gait.walk_speed, gait.run_speed) {
      CreatureCycle::Walk
    } else {
      CreatureCycle::Run
    };
    let rate: f32 = match (kind, &cycle) {
      (CreatureKind::Monster, CreatureCycle::Walk) => speed / gait.walk_speed,
      (CreatureKind::Monster, CreatureCycle::Run) => speed / gait.run_speed,
      _ => 1.0,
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
