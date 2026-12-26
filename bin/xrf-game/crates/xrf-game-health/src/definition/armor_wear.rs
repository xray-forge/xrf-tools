use serde::Serialize;
use xrf_game_contract::HitKind;
use xrf_game_definition::Definition;

/// How much of its condition armour loses to a hit of power 1, by the hit's kind.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct ArmorWear {
  /// To fire.
  #[field(default = 0.0, min = 0)]
  pub burn: f32,
  /// To electricity.
  #[field(default = 0.0, min = 0)]
  pub shock: f32,
  /// To acid and gas.
  #[field(default = 0.0, min = 0)]
  pub chemical_burn: f32,
  /// To radiation.
  #[field(default = 0.0, min = 0)]
  pub radiation: f32,
  /// To what harms the mind.
  #[field(default = 0.0, min = 0)]
  pub telepatic: f32,
  /// To claws, teeth and blades.
  #[field(default = 0.0, min = 0)]
  pub wound: f32,
  /// To a bullet on a bone it armours.
  #[field(default = 0.0, min = 0)]
  pub fire_wound: f32,
  /// To blows and falls.
  #[field(default = 0.0, min = 0)]
  pub strike: f32,
  /// To explosions.
  #[field(default = 0.0, min = 0)]
  pub explosion: f32,
}

impl ArmorWear {
  /// Returns what a hit of `kind` wears it by.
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

  /// Returns every wear by its field.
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
