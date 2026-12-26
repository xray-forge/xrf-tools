use serde::Serialize;
use xrf_game_definition::Definition;

/// Factors of a firearm on its holder's own dispersion. xray16: `CWeapon::m_pdm`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct HolderDispersionFactors {
  /// Factor on the base dispersion of the holder.
  #[field(default = 1.0)]
  pub base: f32,
  /// Factor on the part that grows with speed.
  #[field(default = 1.0)]
  pub velocity: f32,
  /// Factor on the part added by moving fast.
  #[field(default = 1.0)]
  pub acceleration: f32,
  /// Factor on the crouching part.
  #[field(default = 1.0)]
  pub crouch: f32,
  /// Factor on the part of crouching without moving fast.
  #[field(default = 1.0)]
  pub crouch_still: f32,
  /// Factor for rounds of several pellets.
  #[field(default = 1.0)]
  pub buckshot: f32,
}

impl Default for HolderDispersionFactors {
  fn default() -> Self {
    Self {
      base: 1.0,
      velocity: 1.0,
      acceleration: 1.0,
      crouch: 1.0,
      crouch_still: 1.0,
      buckshot: 1.0,
    }
  }
}
