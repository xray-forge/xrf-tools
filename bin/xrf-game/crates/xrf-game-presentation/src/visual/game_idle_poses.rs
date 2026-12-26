use std::sync::Arc;

use xrf_game_animation::{CreatureCycle, CreatureKind};

/// Idle cycle of each creature kind, whose first frame poses a creature until it animates.
///
/// Stalkers use `norm_torso_0_idle_0`, the unarmed torso idle of `stalker_animation_names.cpp`, which keys every bone,
/// so the leg and head partitions are not composed. Monsters use `stand_idle_0`, the first standing idle every class
/// adds. Everything else, including seated traders, uses the `idle` of its visual.
#[derive(Debug)]
pub(crate) struct GameIdlePoses {
  stalker: Arc<str>,
  monster: Arc<str>,
}

impl GameIdlePoses {
  /// Torso motion of the stalkers' idle cycle.
  pub(crate) const STALKER: &'static str = CreatureKind::Stalker.get_motions(&CreatureCycle::Idle)[1];

  /// Whole-body motion of the monsters' idle cycle.
  pub(crate) const MONSTER: &'static str = CreatureKind::Monster.get_motions(&CreatureCycle::Idle)[0];

  /// Returns the idle cycle of `kind`.
  pub(crate) fn get(&self, kind: CreatureKind) -> Arc<str> {
    match kind {
      CreatureKind::Stalker => Arc::clone(&self.stalker),
      CreatureKind::Monster => Arc::clone(&self.monster),
    }
  }
}

impl Default for GameIdlePoses {
  /// Creates the idle cycles, whose names every object visual shares.
  fn default() -> Self {
    Self {
      stalker: Arc::from(Self::STALKER),
      monster: Arc::from(Self::MONSTER),
    }
  }
}
