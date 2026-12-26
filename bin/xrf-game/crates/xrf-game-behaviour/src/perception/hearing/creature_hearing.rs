use serde::Serialize;
use xrf_game_contract::SoundKind;
use xrf_game_definition::Definition;

use crate::perception::hearing::sound_factors::SoundFactors;

/// What a creature makes of the sounds reaching it. xray16: `CSoundMemoryManager` for a stalker, and
/// `CBaseMonster::feel_sound_new` for a monster.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct CreatureHearing {
  /// The least strength of a sound it notices, from 0 for one wholly faded to 1 for one at its ear.
  #[field(default = 0.05, min = 0)]
  pub threshold: f32,
  /// The farthest it hears; without it, as far as a sound carries.
  #[field(min = 0, unit = "metres")]
  pub max_distance: Option<f32>,
  /// Whether a shot it hears at all comes at full strength, however far it was fired.
  #[field(default = false)]
  pub is_shot_whole: bool,
  /// What the strength of each sound is multiplied by.
  pub factors: SoundFactors,
}

impl Default for CreatureHearing {
  /// Hearing every sound as strong as it comes, from wherever it carries.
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
  /// Returns how strong a sound of `kind` reaching it at `strength` from `distance` metres is to it; `None` for one it
  /// does not notice.
  pub(crate) fn weigh(&self, kind: SoundKind, distance: f32, strength: f32) -> Option<f32> {
    if self.max_distance.is_some_and(|farthest| distance > farthest) {
      return None;
    }

    let strength: f32 = if self.is_shot_whole && kind == SoundKind::WeaponShot {
      1.0
    } else {
      strength * self.factors.get(kind)
    };

    (strength >= self.threshold).then_some(strength)
  }
}
