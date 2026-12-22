use std::sync::Arc;

use xrf_game_animation::{CreatureCycle, CreatureKind, CreatureMotion};
use xrf_world::{WorldHostCycle, WorldObjectKey};

/// The motions of each walking creature's cycle as `CreatureKind::get_motions` names them, one `Arc` per motion, by
/// kind and cycle, and each kind's death fallback.
pub(crate) struct GameCreatureCycles {
  stalker: [Vec<Arc<str>>; 3],
  monster: [Vec<Arc<str>>; 3],
  stalker_death_fallback: Arc<str>,
  monster_death_fallback: Arc<str>,
}

impl GameCreatureCycles {
  /// The cycles by speed in the order the tables keep them.
  const CYCLES: [CreatureCycle; 3] = [CreatureCycle::Idle, CreatureCycle::Walk, CreatureCycle::Run];

  pub(crate) fn new() -> Self {
    let names = |kind: CreatureKind| {
      Self::CYCLES
        .each_ref()
        .map(|cycle| kind.get_motions(cycle).iter().map(|name| Arc::from(*name)).collect())
    };

    Self {
      stalker: names(CreatureKind::Stalker),
      monster: names(CreatureKind::Monster),
      stalker_death_fallback: Arc::from(CreatureKind::Stalker.get_death_fallback()),
      monster_death_fallback: Arc::from(CreatureKind::Monster.get_death_fallback()),
    }
  }

  /// Appends the motions `key` plays for the loop's `motion`, from the tick it began on and at its rate, held still
  /// while `is_paused`. A stalker's head, the last motion of a cycle by speed, plays on through every such cycle; a
  /// death motion plays alone, its fallback in place where the visual lacks it, and holds its last frame; a stagger
  /// plays alone too, chosen by what the visual has.
  pub(crate) fn append(
    &self,
    key: WorldObjectKey,
    motion: &CreatureMotion,
    is_paused: bool,
    cycles: &mut Vec<WorldHostCycle>,
  ) {
    let rate: f32 = if is_paused { 0.0 } else { motion.rate };
    let index: usize = match &motion.cycle {
      CreatureCycle::Idle => 0,
      CreatureCycle::Walk => 1,
      CreatureCycle::Run => 2,
      CreatureCycle::Death(name) => {
        let fallback: &Arc<str> = match motion.kind {
          CreatureKind::Stalker => &self.stalker_death_fallback,
          CreatureKind::Monster => &self.monster_death_fallback,
        };

        cycles.push(WorldHostCycle {
          key,
          motion: Arc::clone(name),
          fallback: Some(Arc::clone(fallback)),
          rate,
          play: motion.started,
        });

        return;
      }
      CreatureCycle::Stagger(name) => {
        cycles.push(WorldHostCycle {
          key,
          motion: Arc::clone(name),
          fallback: None,
          rate,
          play: motion.started,
        });

        return;
      }
    };
    let names: &[Arc<str>] = match motion.kind {
      CreatureKind::Stalker => &self.stalker[index],
      CreatureKind::Monster => &self.monster[index],
    };

    for (part, name) in names.iter().enumerate() {
      let is_head: bool = motion.kind == CreatureKind::Stalker && part + 1 == names.len();

      cycles.push(WorldHostCycle {
        key,
        motion: Arc::clone(name),
        fallback: None,
        rate,
        play: if is_head { 0 } else { motion.started },
      });
    }
  }
}
