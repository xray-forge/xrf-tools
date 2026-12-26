use serde::Serialize;
use xrf_game_contract::HitKind;
use xrf_game_definition::Definition;

use crate::definition::hit_immunities_kind::HitImmunitiesKind;

/// Factors on the power of a hit, by the kind of the hit: 1 takes it whole, 0 not at all. xray16: `CHitImmunity`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = HitImmunitiesKind)]
pub struct HitImmunities {
  /// Factor for fire.
  #[field(default = 1.0, min = 0)]
  pub burn: f32,
  /// Factor for electricity.
  #[field(default = 1.0, min = 0)]
  pub shock: f32,
  /// Factor for acid and gas.
  #[field(default = 1.0, min = 0)]
  pub chemical_burn: f32,
  /// Factor for radiation.
  #[field(default = 1.0, min = 0)]
  pub radiation: f32,
  /// Factor for psychic hits.
  #[field(default = 1.0, min = 0)]
  pub telepatic: f32,
  /// Factor for claws, teeth and blades.
  #[field(default = 1.0, min = 0)]
  pub wound: f32,
  /// Factor for bullets.
  #[field(default = 1.0, min = 0)]
  pub fire_wound: f32,
  /// Factor for blows and falls.
  #[field(default = 1.0, min = 0)]
  pub strike: f32,
  /// Factor for explosions.
  #[field(default = 1.0, min = 0)]
  pub explosion: f32,
}

impl Default for HitImmunities {
  /// Creates factors that take every kind of hit in full.
  fn default() -> Self {
    Self {
      burn: 1.0,
      shock: 1.0,
      chemical_burn: 1.0,
      radiation: 1.0,
      telepatic: 1.0,
      wound: 1.0,
      fire_wound: 1.0,
      strike: 1.0,
      explosion: 1.0,
    }
  }
}

impl HitImmunities {
  /// Returns the factor on the power of a hit of `kind`.
  pub fn get(&self, kind: HitKind) -> f32 {
    match kind {
      HitKind::Burn | HitKind::LightBurn => self.burn,
      HitKind::Shock => self.shock,
      HitKind::ChemicalBurn => self.chemical_burn,
      HitKind::Radiation => self.radiation,
      HitKind::Telepatic => self.telepatic,
      HitKind::Wound | HitKind::Wound2 => self.wound,
      HitKind::FireWound => self.fire_wound,
      HitKind::Strike => self.strike,
      HitKind::Explosion => self.explosion,
    }
  }

  /// Returns every factor with its field.
  pub fn list(&self) -> [(&'static str, f32); 9] {
    [
      ("burn", self.burn),
      ("shock", self.shock),
      ("chemical_burn", self.chemical_burn),
      ("radiation", self.radiation),
      ("telepatic", self.telepatic),
      ("wound", self.wound),
      ("fire_wound", self.fire_wound),
      ("strike", self.strike),
      ("explosion", self.explosion),
    ]
  }
}
