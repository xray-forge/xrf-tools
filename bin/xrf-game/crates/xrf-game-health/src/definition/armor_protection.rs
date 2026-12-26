use serde::Serialize;
use xrf_game_contract::HitKind;
use xrf_game_definition::Definition;

/// Power that armour takes off each kind of hit except bullets, at full condition. It counts in full against wounds,
/// strikes and explosions, and a tenth of it against any other kind.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct ArmorProtection {
  /// Protection against fire.
  #[field(default = 0.0)]
  pub burn: f32,
  /// Protection against electricity.
  #[field(default = 0.0)]
  pub shock: f32,
  /// Protection against acid and gas.
  #[field(default = 0.0)]
  pub chemical_burn: f32,
  /// Protection against radiation.
  #[field(default = 0.0)]
  pub radiation: f32,
  /// Protection against psychic hits.
  #[field(default = 0.0)]
  pub telepatic: f32,
  /// Protection against claws, teeth and blades.
  #[field(default = 0.0)]
  pub wound: f32,
  /// Protection against blows and falls.
  #[field(default = 0.0)]
  pub strike: f32,
  /// Protection against explosions.
  #[field(default = 0.0)]
  pub explosion: f32,
}

impl ArmorProtection {
  /// Returns the protection against `kind`, which is 0 for a bullet.
  pub fn get(&self, kind: HitKind) -> f32 {
    match kind {
      HitKind::Burn | HitKind::LightBurn => self.burn,
      HitKind::Shock => self.shock,
      HitKind::ChemicalBurn => self.chemical_burn,
      HitKind::Radiation => self.radiation,
      HitKind::Telepatic => self.telepatic,
      HitKind::Wound | HitKind::Wound2 => self.wound,
      HitKind::FireWound => 0.0,
      HitKind::Strike => self.strike,
      HitKind::Explosion => self.explosion,
    }
  }

  /// Returns every protection with its field.
  pub fn list(&self) -> [(&'static str, f32); 8] {
    [
      ("burn", self.burn),
      ("shock", self.shock),
      ("chemical_burn", self.chemical_burn),
      ("radiation", self.radiation),
      ("telepatic", self.telepatic),
      ("wound", self.wound),
      ("strike", self.strike),
      ("explosion", self.explosion),
    ]
  }
}
