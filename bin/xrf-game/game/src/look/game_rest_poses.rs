use std::sync::Arc;

use xrf_spawn::AlifeClass;

/// The cycle each kind of creature rests in, by its class, whose first frame poses it until it animates: what the
/// engine plays for it standing at ease, one `Arc` a cycle. A class rests in one cycle, so a visual is posed one way.
///
/// A stalker rests in `norm_torso_0_idle_0`, the torso cycle `CStalkerAnimationManager` plays standing unarmed in the
/// normal body state (`stalker_animation_names.cpp`: state `norm_`, `torso_`, weapon `0_`, action `idle_`, variant 0),
/// which keys every bone, legs standing; the legs' own `norm_idle_0` and the head's `head_idle_0`, which the engine
/// plays beside it on their partitions, are not composed. A monster rests in `stand_idle_0`, the first variant of the
/// stand idle every monster class adds (`anim().AddAnim(eAnimStandIdle, "stand_idle_", -1, ...)`). Anything else, a
/// trader sitting at its counter among them, rests in its visual's own `idle`.
pub(crate) struct GameRestPoses {
  stalker: Arc<str>,
  monster: Arc<str>,
}

impl GameRestPoses {
  /// A stalker standing unarmed and at ease.
  pub(crate) const STALKER: &'static str = "norm_torso_0_idle_0";

  /// A monster standing idle.
  pub(crate) const MONSTER: &'static str = "stand_idle_0";

  /// Each rest cycle, held once for every look naming it.
  pub(crate) fn new() -> Self {
    Self {
      stalker: Arc::from(Self::STALKER),
      monster: Arc::from(Self::MONSTER),
    }
  }

  /// The cycle a creature of `class` rests in, none for a class that rests in its visual's own `idle`.
  pub(crate) fn get(&self, class: &AlifeClass) -> Option<Arc<str>> {
    match class {
      AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker => Some(Arc::clone(&self.stalker)),
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster => Some(Arc::clone(&self.monster)),
      _ => None,
    }
  }
}
