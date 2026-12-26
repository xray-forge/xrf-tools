use serde::{Serialize, Serializer};
use xrf_game_config::ConfigReader;
use xrf_game_contract::HitKind;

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

impl Serialize for HitImmunities {
  /// Writes each factor under its kind of hit.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(HitKind::ALL.into_iter().map(|kind| (kind, self.get(kind))))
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

  /// Returns each immunity key with its factor in `HitKind::ALL`'s order, a key two kinds share listed once.
  pub fn get_factors(&self) -> Vec<(&'static str, f32)> {
    let mut factors: Vec<(&'static str, f32)> = Vec::with_capacity(HitKind::ALL.len());

    for kind in HitKind::ALL {
      let key: &'static str = kind.get_immunity_key();

      if factors.iter().all(|(listed, _)| *listed != key) {
        factors.push((key, self.get(kind)));
      }
    }

    factors
  }
}
