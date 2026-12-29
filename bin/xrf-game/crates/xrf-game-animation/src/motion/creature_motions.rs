use std::sync::Arc;

use xrf_game_loop::LoopTime;
use xrf_game_objects::{EntityName, ObjectId};
use xrf_random::{RandomAddress, RandomStream};

use crate::gait::creature_gait::CreatureGait;
use crate::gait::creature_kind::CreatureKind;
use crate::motion::animation_config::AnimationConfig;
use crate::motion::creature_cycle::CreatureCycle;
use crate::motion::creature_motion::CreatureMotion;
use crate::motion::creature_motions_context::CreatureMotionsContext;
use crate::motion::motion_lead::MotionLead;
use crate::state::animation_stores::AnimationStores;

/// Loop system that chooses the cycle of each online stalker and monster whose entity walks, and keeps its start and
/// rate.
///
/// The cycle follows from the speed over the step or from the death motion, so presentation and hits sample the same
/// motion on every run. It must run after every system that moves creatures.
#[derive(Debug)]
pub struct CreatureMotions;

impl CreatureMotions {
  /// Speed below which a creature stands, in metres a second. X-Ray's stalker stands below `EPS_L`. This limit is
  /// wider, because a creature that settles on the ground moves faster than that between two ticks.
  pub const STANDING_SPEED: f32 = 0.1;

  /// Rate below which a monster's cycle plays faster by this same amount (`CControlAnimationBase::update_anim_speed`).
  pub const SLOW_MONSTER_RATE: f32 = 0.5;

  /// Random domain of the death motions. The creature and the tick of its death address each draw.
  pub const DEATH_DOMAIN: u64 = RandomAddress::domain("animation.death");

  /// Updates the cycle of each walking creature from its speed over the step. A new cycle starts from its beginning,
  /// and the same cycle keeps playing at the new rate.
  ///
  /// A creature first seen dead starts a death motion at rate 1 and keeps its last frame, even offline. A creature led
  /// by another system plays the motion of its lead, dead or alive.
  pub fn step(
    time: &LoopTime,
    CreatureMotionsContext {
      config,
      stores,
      objects,
      find_lead,
      find_speed,
      seed,
    }: CreatureMotionsContext<'_>,
  ) {
    let AnimationStores { motions, corpses } = stores;

    for (id, _) in objects.get_online().iter() {
      // Most online objects are items and props, so the creature's row is asked for before its entity's gait.
      let Some(creature) = objects.get_creatures().get(id) else {
        continue;
      };
      let Some(record) = objects.get_records().get(id) else {
        continue;
      };
      let Some(gait) = config.gaits.get(&record.entity) else {
        continue;
      };
      let kind: CreatureKind = gait.kind;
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

      if !creature.is_alive() {
        if current.is_none_or(|motion| !motion.cycle.is_death()) {
          let motion: CreatureMotion = match corpses.remove(id).filter(|motion| motion.kind == kind) {
            Some(fallen) => fallen,
            None => {
              let cycle: CreatureCycle =
                CreatureCycle::Death(Self::choose_death(config, kind, &record.entity, seed, id, time.tick));

              CreatureMotion::begin(kind, cycle, time.tick, 1.0)
            }
          };

          motions.insert(id, motion, time.tick);
        }

        continue;
      }

      corpses.remove(id);

      let (cycle, rate): (CreatureCycle, f32) = match lead {
        Some(MotionLead::Stagger(motion)) => (CreatureCycle::Stagger(motion), 1.0),
        Some(MotionLead::Stand | MotionLead::Hold) => (CreatureCycle::Idle, 1.0),
        None => Self::choose_cycle(gait, find_speed(id)),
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

  /// Returns the death motion of creature `id` that dies at `tick`: one of its entity's, drawn evenly
  /// (`rnd_motion::motion`, `Random.randI(0, size)`), else the one of its kind.
  fn choose_death(
    config: &AnimationConfig,
    kind: CreatureKind,
    entity: &EntityName,
    seed: u64,
    id: ObjectId,
    tick: u64,
  ) -> Arc<str> {
    let motions: &[Arc<str>] = config.deaths.get(entity);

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

  /// Returns the cycle and rate of a creature of `gait` that moves at `speed` metres a second.
  ///
  /// It stands below [`Self::STANDING_SPEED`], walks up to the middle of its walking and running speeds, and runs above
  /// it. A stalker plays at rate 1. A monster plays at its speed divided by the entity's, plus
  /// [`Self::SLOW_MONSTER_RATE`] where that is below [`Self::SLOW_MONSTER_RATE`] (`CControlAnimationBase`).
  pub fn choose_cycle(gait: &CreatureGait, speed: f32) -> (CreatureCycle, f32) {
    let cycle: CreatureCycle = if speed < Self::STANDING_SPEED {
      CreatureCycle::Idle
    } else if speed < f32::midpoint(gait.walk_speed, gait.run_speed) {
      CreatureCycle::Walk
    } else {
      CreatureCycle::Run
    };
    let rate: f32 = match (gait.kind, &cycle) {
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
}
