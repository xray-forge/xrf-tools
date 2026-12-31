use serde::Serialize;
use xrf_game_contract::SoundKind;
use xrf_game_definition::Definition;

use crate::perception::hearing::sound_factors::SoundFactors;

/// Hearing of a creature, as in X-Ray's `CSoundMemoryManager` for a stalker and `CBaseMonster::feel_sound_new` for a
/// monster.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct CreatureHearing {
  /// Least strength of a sound the creature notices, from 0 for a fully faded sound to 1 for a sound at its ear.
  #[field(default = 0.05, min = 0)]
  pub threshold: f32,
  /// Greatest distance at which the creature hears; without it, as far as each sound carries.
  #[field(min = 0, unit = "metres")]
  pub max_distance: Option<f32>,
  /// Whether a shot or an explosion the creature can hear arrives at full strength from any distance.
  #[field(default = false)]
  pub is_shot_whole: bool,
  /// Factors on the strength of each sound, by its source.
  pub factors: SoundFactors,
}

impl Default for CreatureHearing {
  /// Creates hearing that takes every sound at its own strength and range.
  fn default() -> Self {
    Self {
      threshold: 0.05,
      max_distance: None,
      is_shot_whole: false,
      factors: SoundFactors::default(),
    }
  }
}

impl CreatureHearing {
  /// Returns the strength of a sound of `kind` that arrives with `strength` from `distance` metres, or `None` when the
  /// creature does not notice it.
  pub(crate) fn weigh(&self, kind: SoundKind, distance: f32, strength: f32) -> Option<f32> {
    if self.max_distance.is_some_and(|farthest| distance > farthest) {
      return None;
    }

    let strength: f32 = if self.is_shot_whole && matches!(kind, SoundKind::WeaponShot | SoundKind::Explosion) {
      1.0
    } else {
      strength * self.factors.get(kind)
    };

    (strength >= self.threshold).then_some(strength)
  }
}
