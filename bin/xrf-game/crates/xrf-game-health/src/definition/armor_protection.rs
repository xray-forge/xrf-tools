use serde::Serialize;
use xrf_game_contract::HitKind;
use xrf_game_definition::Definition;

/// What armour takes off the power of each kind of hit but a bullet's, at whole condition: all of it off a wound, a
/// strike or an explosion, and a tenth of it off any other.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct ArmorProtection {
  /// Off fire.
  #[field(default = 0.0)]
  pub burn: f32,
  /// Off electricity.
  #[field(default = 0.0)]
  pub shock: f32,
  /// Off acid and gas.
  #[field(default = 0.0)]
  pub chemical_burn: f32,
  /// Off radiation.
  #[field(default = 0.0)]
  pub radiation: f32,
  /// Off what harms the mind.
  #[field(default = 0.0)]
  pub telepatic: f32,
  /// Off claws, teeth and blades.
  #[field(default = 0.0)]
  pub wound: f32,
  /// Off blows and falls.
  #[field(default = 0.0)]
  pub strike: f32,
  /// Off explosions.
  #[field(default = 0.0)]
  pub explosion: f32,
}

impl ArmorProtection {
  /// Returns what is taken off `kind`'s power; nothing off a bullet's, which meets the plates.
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

  /// Returns every protection by its field.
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
