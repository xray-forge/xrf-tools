use std::sync::Arc;

use xrf_game_animation::{CreatureCycle, CreatureKind};
use xrf_spawn::AlifeClass;

/// Idle cycle per creature class, whose first frame poses it until it animates, one `Arc` per cycle. Stalkers idle in
/// `norm_torso_0_idle_0`, the unarmed normal torso idle from `stalker_animation_names.cpp` that keys every bone (leg
/// and head partitions are not composed); monsters in `stand_idle_0`, the first stand idle every class adds. Everything
/// else, seated traders included, uses its visual's `idle`.
pub(crate) struct GameIdlePoses {
  stalker: Arc<str>,
  monster: Arc<str>,
}

impl GameIdlePoses {
  /// Unarmed stalker at ease: its idle cycle's torso motion.
  pub(crate) const STALKER: &'static str = CreatureKind::Stalker.get_motions(&CreatureCycle::Idle)[1];

  /// Idle standing monster: its idle cycle's whole-body motion.
  pub(crate) const MONSTER: &'static str = CreatureKind::Monster.get_motions(&CreatureCycle::Idle)[0];

  /// Creates the idle cycles, each shared by every object visual naming it.
  pub(crate) fn new() -> Self {
    Self {
      stalker: Arc::from(Self::STALKER),
      monster: Arc::from(Self::MONSTER),
    }
  }

  /// Returns the idle cycle of `class`; `None` when it uses its visual's `idle`.
  pub(crate) fn get(&self, class: &AlifeClass) -> Option<Arc<str>> {
    match class {
      AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker => Some(Arc::clone(&self.stalker)),
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster => Some(Arc::clone(&self.monster)),
      _ => None,
    }
  }
}
