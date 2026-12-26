use serde::Serialize;
use xrf_game_contract::HitKind;
use xrf_game_definition::Definition;

/// Condition that armour loses to a hit of power 1, by the kind of the hit.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct ArmorWear {
  /// Loss to fire.
  #[field(default = 0.0, min = 0)]
  pub burn: f32,
  /// Loss to electricity.
  #[field(default = 0.0, min = 0)]
  pub shock: f32,
  /// Loss to acid and gas.
  #[field(default = 0.0, min = 0)]
  pub chemical_burn: f32,
  /// Loss to radiation.
  #[field(default = 0.0, min = 0)]
  pub radiation: f32,
  /// Loss to psychic hits.
  #[field(default = 0.0, min = 0)]
  pub telepatic: f32,
  /// Loss to claws, teeth and blades.
  #[field(default = 0.0, min = 0)]
  pub wound: f32,
  /// Loss to a bullet on a bone with armour.
  #[field(default = 0.0, min = 0)]
  pub fire_wound: f32,
  /// Loss to blows and falls.
  #[field(default = 0.0, min = 0)]
  pub strike: f32,
  /// Loss to explosions.
  #[field(default = 0.0, min = 0)]
  pub explosion: f32,
}

impl ArmorWear {
  /// Returns the condition lost to a hit of `kind`.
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

  /// Returns every loss with its field.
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
