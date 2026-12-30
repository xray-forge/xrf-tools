use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::damage_type_values::DamageTypeValues;
use crate::definition::hit_immunities_kind::HitImmunitiesKind;

/// Factors on the power of a creature's hits, by damage type. xray16: `CHitImmunity`.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
#[definition(kind = HitImmunitiesKind)]
pub struct HitImmunities {
  /// Factor on the hits of each type: 1 takes them whole, 0 not at all. A type left out is taken whole.
  #[field(min = 0)]
  pub factors: DamageTypeValues,
}

impl HitImmunities {
  /// Returns the factor on the hits of `damage_type`.
  pub fn get(&self, damage_type: &str) -> f32 {
    self.factors.get(damage_type).copied().unwrap_or(1.0)
  }
}
