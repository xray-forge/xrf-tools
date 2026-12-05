use xrf_game_config::ConfigReader;

use crate::hit::hit_kind::HitKind;

/// The factor each hit kind's power is taken by, `CHitImmunity` as an `immunities_sect` gives it: 1 takes it whole, 0
/// not at all.
#[derive(Clone, Debug, PartialEq)]
pub struct HitImmunities {
  factors: [f32; HitKind::ALL.len()],
}

impl Default for HitImmunities {
  /// Taking every kind whole.
  fn default() -> Self {
    Self {
      factors: [1.0; HitKind::ALL.len()],
    }
  }
}

impl HitImmunities {
  /// Reads an immunities section as `CHitImmunity::LoadImmunities` does, every key required, a missing one taking its
  /// kind whole.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      factors: HitKind::ALL.map(|kind| section.require_or(kind.get_immunity_key(), 1.0)),
    }
  }

  /// Returns the factor `kind`'s power is taken by.
  pub fn get(&self, kind: HitKind) -> f32 {
    self.factors[kind.get_index()]
  }
}
