use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::hit_immunities::HitImmunities;

/// Factors on the power of a hit, by the kind of the hit, that stand in for a creature's own: 1 takes it whole, 0 not
/// at all. A kind left out keeps the creature's.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct HitImmunityOverrides {
  /// Factor for fire.
  #[field(min = 0)]
  pub burn: Option<f32>,
  /// Factor for electricity.
  #[field(min = 0)]
  pub shock: Option<f32>,
  /// Factor for acid and gas.
  #[field(min = 0)]
  pub chemical_burn: Option<f32>,
  /// Factor for radiation.
  #[field(min = 0)]
  pub radiation: Option<f32>,
  /// Factor for psychic hits.
  #[field(min = 0)]
  pub telepatic: Option<f32>,
  /// Factor for claws, teeth and blades.
  #[field(min = 0)]
  pub wound: Option<f32>,
  /// Factor for bullets.
  #[field(min = 0)]
  pub fire_wound: Option<f32>,
  /// Factor for blows and falls.
  #[field(min = 0)]
  pub strike: Option<f32>,
  /// Factor for explosions.
  #[field(min = 0)]
  pub explosion: Option<f32>,
}

impl HitImmunityOverrides {
  /// Returns whether no kind has a factor.
  pub fn is_empty(&self) -> bool {
    *self == Self::default()
  }

  /// Returns `immunities` with the factors given here in place of its own.
  pub fn apply(&self, immunities: &HitImmunities) -> HitImmunities {
    HitImmunities {
      burn: self.burn.unwrap_or(immunities.burn),
      shock: self.shock.unwrap_or(immunities.shock),
      chemical_burn: self.chemical_burn.unwrap_or(immunities.chemical_burn),
      radiation: self.radiation.unwrap_or(immunities.radiation),
      telepatic: self.telepatic.unwrap_or(immunities.telepatic),
      wound: self.wound.unwrap_or(immunities.wound),
      fire_wound: self.fire_wound.unwrap_or(immunities.fire_wound),
      strike: self.strike.unwrap_or(immunities.strike),
      explosion: self.explosion.unwrap_or(immunities.explosion),
    }
  }
}
