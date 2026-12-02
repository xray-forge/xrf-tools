use std::sync::Arc;

use xrf_spawn::AlifeClass;

/// Rest cycle per creature class, whose first frame poses it until it animates, one `Arc` per cycle. Stalkers rest in
/// `norm_torso_0_idle_0`, the unarmed normal torso idle from `stalker_animation_names.cpp` that keys every bone (leg
/// and head partitions are not composed); monsters in `stand_idle_0`, the first stand idle every class adds. Everything
/// else, seated traders included, uses its visual's `idle`.
pub(crate) struct GameRestPoses {
  stalker: Arc<str>,
  monster: Arc<str>,
}

impl GameRestPoses {
  /// Unarmed stalker at ease.
  pub(crate) const STALKER: &'static str = "norm_torso_0_idle_0";

  /// Idle standing monster.
  pub(crate) const MONSTER: &'static str = "stand_idle_0";

  /// Creates the rest cycles, each shared by every look naming it.
  pub(crate) fn new() -> Self {
    Self {
      stalker: Arc::from(Self::STALKER),
      monster: Arc::from(Self::MONSTER),
    }
  }

  /// Returns the rest cycle of `class`; `None` when it uses its visual's `idle`.
  pub(crate) fn get(&self, class: &AlifeClass) -> Option<Arc<str>> {
    match class {
      AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker => Some(Arc::clone(&self.stalker)),
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster => Some(Arc::clone(&self.monster)),
      _ => None,
    }
  }
}
