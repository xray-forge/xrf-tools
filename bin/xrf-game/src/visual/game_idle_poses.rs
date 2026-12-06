use std::sync::Arc;

use xrf_game_animation::{CreatureCycle, CreatureKind};

/// Idle cycle per creature kind, whose first frame poses it until it animates, one `Arc` per cycle. Stalkers idle in
/// `norm_torso_0_idle_0`, the unarmed normal torso idle from `stalker_animation_names.cpp` that keys every bone (leg
/// and head partitions are not composed); monsters in `stand_idle_0`, the first stand idle every class adds. Everything
/// else, seated traders included, uses its visual's `idle`.
#[derive(Debug)]
pub(crate) struct GameIdlePoses {
  stalker: Arc<str>,
  monster: Arc<str>,
}

impl GameIdlePoses {
  /// Unarmed stalker at ease: its idle cycle's torso motion.
  pub(crate) const STALKER: &'static str = CreatureKind::Stalker.get_motions(&CreatureCycle::Idle)[1];

  /// Idle standing monster: its idle cycle's whole-body motion.
  pub(crate) const MONSTER: &'static str = CreatureKind::Monster.get_motions(&CreatureCycle::Idle)[0];

  /// Returns the idle cycle a creature of `kind` rests in.
  pub(crate) fn get(&self, kind: CreatureKind) -> Arc<str> {
    match kind {
      CreatureKind::Stalker => Arc::clone(&self.stalker),
      CreatureKind::Monster => Arc::clone(&self.monster),
    }
  }
}

impl Default for GameIdlePoses {
  /// Creates the idle cycles, each shared by every object visual naming it.
  fn default() -> Self {
    Self {
      stalker: Arc::from(Self::STALKER),
      monster: Arc::from(Self::MONSTER),
    }
  }
}
