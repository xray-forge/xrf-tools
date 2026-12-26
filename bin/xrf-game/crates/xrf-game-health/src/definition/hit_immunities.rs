use serde::Serialize;
use xrf_game_contract::HitKind;
use xrf_game_definition::Definition;

use crate::definition::hit_immunities_kind::HitImmunitiesKind;

/// What the power of a hit is multiplied by, by the hit's kind: 1 takes it whole, 0 not at all. xray16: `CHitImmunity`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = HitImmunitiesKind)]
pub struct HitImmunities {
  /// For fire.
  #[field(default = 1.0, min = 0)]
  pub burn: f32,
  /// For electricity.
  #[field(default = 1.0, min = 0)]
  pub shock: f32,
  /// For acid and gas.
  #[field(default = 1.0, min = 0)]
  pub chemical_burn: f32,
  /// For radiation.
  #[field(default = 1.0, min = 0)]
  pub radiation: f32,
  /// For what harms the mind.
  #[field(default = 1.0, min = 0)]
  pub telepatic: f32,
  /// For claws, teeth and blades.
  #[field(default = 1.0, min = 0)]
  pub wound: f32,
  /// For bullets.
  #[field(default = 1.0, min = 0)]
  pub fire_wound: f32,
  /// For blows and falls.
  #[field(default = 1.0, min = 0)]
  pub strike: f32,
  /// For explosions.
  #[field(default = 1.0, min = 0)]
  pub explosion: f32,
}

impl Default for HitImmunities {
  /// Taking every kind whole.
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
  /// Returns what the power of a hit of `kind` is multiplied by.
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

  /// Returns every immunity by its field.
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
