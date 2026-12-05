use xrf_game_objects::{StateDigest, StateHasher};

use crate::hit::hit_kind::HitKind;
use crate::wound::creature_wound::CreatureWound;

/// A creature's open wounds, `CEntityCondition`'s wound list: one a bone, in the order they opened.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatureWounds {
  wounds: Vec<CreatureWound>,
}

impl StateDigest for CreatureWounds {
  fn digest(&self, hasher: &mut StateHasher) {
    self.wounds.digest(hasher);
  }
}

impl CreatureWounds {
  /// The most a creature bleeds by, its wounds' sizes together (`BleedingSpeed`).
  pub const MAX_BLEEDING: f32 = 10.0;

  /// Returns the open wounds in the order they opened.
  pub fn get_wounds(&self) -> &[CreatureWound] {
    &self.wounds
  }

  /// Whether no wound is open.
  pub fn is_empty(&self) -> bool {
    self.wounds.is_empty()
  }

  /// Widens the wound on `bone` by `size` of `kind`, opening one there if there is none (`AddWound`).
  pub fn open(&mut self, bone: Option<&str>, (kind, size): (HitKind, f32)) {
    let index: usize = match self.wounds.iter().position(|wound| wound.bone.as_deref() == bone) {
      Some(index) => index,
      None => {
        self.wounds.push(CreatureWound::new(bone.map(String::from)));
        self.wounds.len() - 1
      }
    };

    self.wounds[index].open((kind, size));
  }

  /// Returns what the creature bleeds by (`BleedingSpeed`): its wounds' sizes together by `factor` (`bleed_speed_k`),
  /// held between none and the most.
  pub fn get_bleeding(&self, factor: f32) -> f32 {
    // Folded from 0, as `sum` starts floats at -0.
    let size: f32 = self.wounds.iter().fold(0.0, |total, wound| total + wound.get_size());

    (size * factor).clamp(0.0, Self::MAX_BLEEDING)
  }

  /// Closes every wound by `amount`, a kind below `min_size` closing whole (`ChangeBleeding`), and forgets the closed
  /// ones (`UpdateWounds`).
  pub fn close(&mut self, (amount, min_size): (f32, f32)) {
    for wound in &mut self.wounds {
      wound.close((amount, min_size));
    }

    self.wounds.retain(|wound| !wound.is_closed());
  }
}
