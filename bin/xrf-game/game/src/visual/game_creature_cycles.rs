use std::sync::Arc;

use xrf_game_animation::{CreatureCycle, CreatureKind, CreatureMotion};
use xrf_world::{WorldHostCycle, WorldObjectKey};

/// The motions of each walking creature's cycle as `CreatureKind::get_motions` names them, one `Arc` per motion, by
/// kind and cycle.
pub(crate) struct GameCreatureCycles {
  stalker: [Vec<Arc<str>>; 3],
  monster: [Vec<Arc<str>>; 3],
}

impl GameCreatureCycles {
  /// The cycles in the order the tables keep them.
  const CYCLES: [CreatureCycle; 3] = [CreatureCycle::Idle, CreatureCycle::Walk, CreatureCycle::Run];

  pub(crate) fn new() -> Self {
    let names = |kind: CreatureKind| {
      Self::CYCLES.map(|cycle| kind.get_motions(cycle).iter().map(|name| Arc::from(*name)).collect())
    };

    Self {
      stalker: names(CreatureKind::Stalker),
      monster: names(CreatureKind::Monster),
    }
  }

  /// Appends the motions `key` plays for the loop's `motion`, from the tick it began on and at its rate, held still
  /// while `is_paused`. A stalker's head, its last motion, plays on through every cycle.
  pub(crate) fn append(
    &self,
    key: WorldObjectKey,
    (motion, is_paused): (&CreatureMotion, bool),
    cycles: &mut Vec<WorldHostCycle>,
  ) {
    let index: usize = match motion.cycle {
      CreatureCycle::Idle => 0,
      CreatureCycle::Walk => 1,
      CreatureCycle::Run => 2,
    };
    let names: &[Arc<str>] = match motion.kind {
      CreatureKind::Stalker => &self.stalker[index],
      CreatureKind::Monster => &self.monster[index],
    };
    let rate: f32 = if is_paused { 0.0 } else { motion.rate };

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
